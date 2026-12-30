//! A server for the Model Context Protocol, so that assistants such as Claude can use Liftoff.
//!
//! It talks JSON-RPC over standard input and output, one message per line. It follows the revision
//! 2026-07-28 and the older ones that start with `initialize`:
//! <https://modelcontextprotocol.io/specification/2026-07-28>.

mod tools;

use std::io::{self, BufRead, Write};

use liftoff_adapters::airfoil_library::AirfoilLibrary;
use serde_json::{Value, json};

const VERSION: &str = "2026-07-28";
/// These begin with a handshake. The newest one comes first.
const HANDSHAKE_VERSIONS: [&str; 3] = ["2025-11-25", "2025-06-18", "2024-11-05"];
const VERSION_FIELD: &str = "io.modelcontextprotocol/protocolVersion";
const CAPABILITIES_FIELD: &str = "io.modelcontextprotocol/clientCapabilities";
/// The tools change only with a new version of Liftoff.
const LIFETIME_MS: u32 = 3_600_000;

const PARSE_ERROR: i32 = -32700;
const INVALID_REQUEST: i32 = -32600;
const METHOD_NOT_FOUND: i32 = -32601;
const INVALID_PARAMS: i32 = -32602;
const UNSUPPORTED_VERSION: i32 = -32022;

const INSTRUCTIONS: &str = "\
Liftoff designs model gliders. It calculates center of gravity, stability, performance, spar and \
wing joiner, and saves the plan in full size.

A model has one or more variants. Lengths are in mm, positions of the center of gravity and the \
neutral point are behind the leading edge of the wing root. The sections of a surface describe its \
right half from the root to the tip. Leave out what the user has not decided: Liftoff suggests a \
wing loading, a static margin and a horizontal tail, and names them in `suggestions`.

Usual way: create_model or read_model, change the variants, calculate_model until the results fit, \
then save_model. Take airfoil names from search_airfoils. analyze_airfoils is a wind tunnel: it \
compares airfoils and tests a new outline, which then goes into `airfoils` of the model. Look at `problem`, `sparProblem`, \
`missingAirfoils` and `unknownFields` in each result.

The center of gravity is in `stability.centersOfGravityMm`: safe for the first flights, glide and \
speed for later. The positions in `details` ignore the sweep.

A V-tail lies in `horizontalTail.vTail` with its opening angle and its real size along the slanted \
halves. A suggested size goes into `vTail` too. `stability.vTail` tells which area works as horizontal and as vertical tail; compare the \
second one with `details.verticalTailAreaDm2`. The decalage is measured in the vertical, parallel to \
the fuselage. The calculation of V-tails is not yet confirmed with real models, so tell the user.

Tell the user that the spar and joiner values contain no safety margin, and that a new model needs \
a careful first flight.";

struct RpcError {
    code: i32,
    message: String,
    data: Option<Value>,
}

impl RpcError {
    fn new(code: i32, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
            data: None,
        }
    }
}

/// Answers until the client closes the input.
pub fn serve(library: AirfoilLibrary) -> io::Result<()> {
    let mut output = io::stdout().lock();
    for line in io::stdin().lock().split(b'\n') {
        if let Some(answer) = answer(&line?, &library) {
            writeln!(output, "{answer}")?;
            output.flush()?;
        }
    }
    Ok(())
}

/// `None` for a notification.
fn answer(message: &[u8], library: &AirfoilLibrary) -> Option<Value> {
    if message.trim_ascii().is_empty() {
        return None;
    }
    let (id, result) = match serde_json::from_slice::<Value>(message) {
        Err(error) => {
            let error = RpcError::new(PARSE_ERROR, error.to_string());
            (Value::Null, Err(error))
        }
        Ok(message) => match (message.get("id"), message["method"].as_str()) {
            (Some(id), Some(method)) => {
                let result = result(method, &message["params"], library);
                (id.clone(), result)
            }
            (None, Some(_)) => return None,
            (id, None) => {
                let error = RpcError::new(INVALID_REQUEST, "The method is missing");
                (id.cloned().unwrap_or_default(), Err(error))
            }
        },
    };
    Some(match result {
        Ok(result) => json!({ "jsonrpc": "2.0", "id": id, "result": result }),
        Err(error) => {
            let mut body = json!({ "code": error.code, "message": error.message });
            if let Some(data) = error.data {
                body["data"] = data;
            }
            json!({ "jsonrpc": "2.0", "id": id, "error": body })
        }
    })
}

fn result(method: &str, params: &Value, library: &AirfoilLibrary) -> Result<Value, RpcError> {
    let is_current = is_current(method, params)?;
    let mut result = match method {
        "initialize" => return Ok(initialize(params)),
        "ping" => json!({}),
        "server/discover" => json!({
            "supportedVersions": [VERSION],
            "capabilities": { "tools": {} },
            "instructions": INSTRUCTIONS,
            "_meta": { "io.modelcontextprotocol/serverInfo": server_info() },
        }),
        "tools/list" => json!({ "tools": tools::list() }),
        "tools/call" => call(params, library)?,
        _ => {
            let message = format!("Unknown method: {method}");
            return Err(RpcError::new(METHOD_NOT_FOUND, message));
        }
    };
    if is_current {
        result["resultType"] = "complete".into();
        if method != "tools/call" {
            result["ttlMs"] = LIFETIME_MS.into();
            result["cacheScope"] = "public".into();
        }
    }
    Ok(result)
}

/// Since 2026-07-28 every request names its version. The older ones do it only in the handshake.
fn is_current(method: &str, params: &Value) -> Result<bool, RpcError> {
    let meta = &params["_meta"];
    let version = match &meta[VERSION_FIELD] {
        Value::String(version) => version,
        Value::Null if method != "server/discover" => return Ok(false),
        _ => {
            let message = format!("_meta needs {VERSION_FIELD}");
            return Err(RpcError::new(INVALID_PARAMS, message));
        }
    };
    if version != VERSION {
        let supported: Vec<_> = [VERSION].into_iter().chain(HANDSHAKE_VERSIONS).collect();
        return Err(RpcError {
            data: Some(json!({ "supported": supported, "requested": version })),
            ..RpcError::new(UNSUPPORTED_VERSION, "Unsupported protocol version")
        });
    }
    if !meta[CAPABILITIES_FIELD].is_object() {
        let message = format!("_meta needs {CAPABILITIES_FIELD}");
        return Err(RpcError::new(INVALID_PARAMS, message));
    }
    Ok(true)
}

fn initialize(params: &Value) -> Value {
    let requested = params["protocolVersion"].as_str();
    let known = HANDSHAKE_VERSIONS.into_iter();
    let version = known.clone().find(|v| Some(*v) == requested);
    json!({
        "protocolVersion": version.unwrap_or(HANDSHAKE_VERSIONS[0]),
        "capabilities": { "tools": {} },
        "serverInfo": server_info(),
        "instructions": INSTRUCTIONS,
    })
}

fn server_info() -> Value {
    json!({ "name": "liftoff", "title": "Liftoff", "version": env!("CARGO_PKG_VERSION") })
}

fn call(params: &Value, library: &AirfoilLibrary) -> Result<Value, RpcError> {
    let name = params["name"].as_str().unwrap_or_default();
    let result = tools::call(name, &params["arguments"], library).ok_or_else(|| {
        let message = format!("Unknown tool: {name}");
        RpcError::new(INVALID_PARAMS, message)
    })?;
    // The assistant can correct a wrong input, so it is no error of the protocol.
    let (text, is_error) = match result {
        Ok(value) => (value.to_string(), false),
        Err(error) => (error.to_string(), true),
    };
    Ok(json!({ "content": [{ "type": "text", "text": text }], "isError": is_error }))
}
