//! Connects the assistants on this computer with the command line inside the app.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::{env, fs, io};

use liftoff_use_cases::model_files::write_file;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

use crate::documents::FileProblem;

const SERVER_NAME: &str = "liftoff";
const SKILL_NAME: &str = "liftoff-design";
const SKILL: &str = include_str!("../../../../skills/liftoff-design/SKILL.md");

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Assistant {
    /// The app for the desktop.
    Claude,
    ClaudeCode,
    /// The app for the desktop shares its configuration with Codex.
    ChatGpt,
    /// The app, its command line and its editor share one configuration.
    Antigravity,
    /// Google replaced it with Antigravity for private users. Companies still use it.
    GeminiCli,
}

impl Assistant {
    const ALL: [Self; 5] = [
        Self::Claude,
        Self::ClaudeCode,
        Self::ChatGpt,
        Self::Antigravity,
        Self::GeminiCli,
    ];
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Connection {
    /// The assistant is not on this computer.
    NotFound,
    NotConnected,
    Connected,
    /// Connected with a Liftoff in another place or with another folder of airfoils.
    Outdated,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum SkillState {
    /// No assistant on this computer reads skills from a folder.
    NotPossible,
    NotInstalled,
    Installed,
    /// Differs from the one of this Liftoff, or one of the assistants does not have it.
    Outdated,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AssistantsView {
    /// False if this Liftoff is not installed, for example if it runs from the disk image.
    can_connect: bool,
    assistants: Vec<AssistantView>,
    skill: SkillState,
}

#[derive(Debug, Serialize)]
struct AssistantView {
    assistant: Assistant,
    connection: Connection,
}

/// Where the assistants keep their files, and how they start Liftoff.
pub struct Assistants {
    home: PathBuf,
    claude_folder: PathBuf,
    claude_code: Option<PathBuf>,
    server: Server,
}

#[derive(Debug, Clone, PartialEq)]
struct Server {
    program: PathBuf,
    arguments: Vec<String>,
}

impl Assistants {
    /// `configuration` is the folder in which programs keep their settings.
    pub fn new(home: PathBuf, configuration: &Path, own_airfoils: &Path) -> io::Result<Self> {
        let program = env::current_exe()?;
        let program = program.with_file_name(format!("liftoff{}", env::consts::EXE_SUFFIX));
        let own_airfoils = own_airfoils.to_string_lossy().into_owned();
        Ok(Self {
            claude_folder: claude_folder(&home, configuration),
            claude_code: find_claude_code(&home),
            home,
            server: Server {
                program,
                arguments: vec!["mcp".to_owned(), "--airfoils".to_owned(), own_airfoils],
            },
        })
    }

    pub fn view(&self) -> AssistantsView {
        let assistants = Assistant::ALL.map(|assistant| AssistantView {
            assistant,
            connection: self.connection(assistant),
        });
        AssistantsView {
            can_connect: self.server.is_installed(),
            assistants: assistants.into(),
            skill: self.skill_state(),
        }
    }

    fn connection(&self, assistant: Assistant) -> Connection {
        let is_here = match assistant {
            Assistant::Claude => self.claude_folder.is_dir(),
            Assistant::ClaudeCode => self.claude_code.is_some(),
            Assistant::ChatGpt => self.home.join(".codex").is_dir(),
            Assistant::Antigravity => ["config", "antigravity", "antigravity-cli"]
                .iter()
                .any(|folder| self.home.join(".gemini").join(folder).is_dir()),
            Assistant::GeminiCli => self.configuration_file(assistant).is_file(),
        };
        // An unreadable file is reported when the user connects.
        match self.connected_server(assistant).unwrap_or_default() {
            _ if !is_here => Connection::NotFound,
            None => Connection::NotConnected,
            Some(server) if server == self.server => Connection::Connected,
            Some(_) => Connection::Outdated,
        }
    }

    fn connected_server(&self, assistant: Assistant) -> Result<Option<Server>, FileProblem> {
        let path = self.configuration_file(assistant);
        let entry = if assistant == Assistant::ChatGpt {
            let content = parse_toml(&read(&path)?)?;
            let entry = content.get("mcp_servers").and_then(|s| s.get(SERVER_NAME));
            entry.map(serde_json::to_value).transpose()
        } else {
            let content = parse_json(&read(&path)?)?;
            let entry = content.get("mcpServers").and_then(|s| s.get(SERVER_NAME));
            Ok(entry.cloned())
        };
        let entry = entry.map_err(|_| FileProblem::Unreadable)?;
        Ok(entry.as_ref().map(Server::from_json))
    }

    fn configuration_file(&self, assistant: Assistant) -> PathBuf {
        match assistant {
            Assistant::Claude => self.claude_folder.join("claude_desktop_config.json"),
            Assistant::ClaudeCode => self.home.join(".claude.json"),
            Assistant::ChatGpt => self.home.join(".codex/config.toml"),
            Assistant::Antigravity => self.home.join(".gemini/config/mcp_config.json"),
            Assistant::GeminiCli => self.home.join(".gemini/settings.json"),
        }
    }

    /// Also renews an outdated connection.
    pub fn connect(&self, assistant: Assistant) -> Result<(), FileProblem> {
        if !self.server.is_installed() {
            return Err(FileProblem::Inaccessible);
        }
        self.change(assistant, Some(&self.server))
    }

    pub fn disconnect(&self, assistant: Assistant) -> Result<(), FileProblem> {
        self.change(assistant, None)
    }

    fn change(&self, assistant: Assistant, server: Option<&Server>) -> Result<(), FileProblem> {
        if assistant == Assistant::ClaudeCode {
            return self.change_claude_code(server);
        }
        let path = self.configuration_file(assistant);
        let before = read(&path)?;
        let after = match assistant {
            Assistant::ChatGpt => with_server_in_toml(&before, server)?,
            _ => with_server_in_json(&before, server)?,
        };
        if after != before {
            write_configuration(&path, &after)?;
        }
        Ok(())
    }

    /// Claude Code changes its file all the time while it runs, so only it may write there.
    fn change_claude_code(&self, server: Option<&Server>) -> Result<(), FileProblem> {
        let program = self.claude_code.as_ref();
        let program = program.ok_or(FileProblem::Inaccessible)?;
        let scope = ["--scope", "user"];
        if self.connected_server(Assistant::ClaudeCode)?.is_some() {
            let remove = ["mcp", "remove", scope[0], scope[1], SERVER_NAME];
            run(program, &remove.map(str::to_owned))?;
        }
        if let Some(server) = server {
            let add = ["mcp", "add", scope[0], scope[1], SERVER_NAME, "--"];
            let mut arguments = add.map(str::to_owned).to_vec();
            arguments.push(server.program_text());
            arguments.extend(server.arguments.iter().cloned());
            run(program, &arguments)?;
        }
        Ok(())
    }

    fn skill_files(&self) -> Vec<PathBuf> {
        let has = |folder: &str| self.home.join(folder).is_dir();
        let folders = [
            (has(".claude"), ".claude/skills"),
            (has(".codex") || has(".gemini"), ".agents/skills"),
        ];
        let folders = folders.iter().filter(|(is_used, _)| *is_used);
        folders
            .map(|(_, folder)| self.home.join(folder).join(SKILL_NAME).join("SKILL.md"))
            .collect()
    }

    fn installed_skills(&self) -> Vec<Option<String>> {
        let files = self.skill_files().into_iter();
        files.map(|path| fs::read_to_string(path).ok()).collect()
    }

    fn skill_state(&self) -> SkillState {
        let installed = self.installed_skills();
        if installed.is_empty() {
            SkillState::NotPossible
        } else if installed.iter().all(Option::is_none) {
            SkillState::NotInstalled
        } else if installed.iter().all(|s| s.as_deref() == Some(SKILL)) {
            SkillState::Installed
        } else {
            SkillState::Outdated
        }
    }

    /// An earlier Liftoff installed the skill, or the user changed it.
    pub fn has_other_skill(&self) -> bool {
        let installed = self.installed_skills();
        installed.iter().flatten().any(|text| text != SKILL)
    }

    /// Replaces an older one.
    pub fn install_skill(&self) -> io::Result<()> {
        for path in self.skill_files() {
            fs::create_dir_all(path.parent().unwrap_or(&self.home))?;
            write_file(&path, SKILL.as_bytes())?;
        }
        Ok(())
    }

    /// Other files in the folder of the skill stay.
    pub fn remove_skill(&self) -> io::Result<()> {
        for path in self.skill_files().iter().filter(|path| path.exists()) {
            fs::remove_file(path)?;
            if let Some(folder) = path.parent() {
                // Fails if the user keeps something there.
                let _ = fs::remove_dir(folder);
            }
        }
        Ok(())
    }
}

/// Changes when a new Liftoff brings another skill.
pub fn skill_fingerprint() -> String {
    // FNV-1a, because the hash of the standard library can change with each version of Rust.
    let hash = SKILL.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
    });
    format!("{hash:016x}")
}

impl Server {
    /// macOS runs an app from a temporary place until the user moves it to another folder.
    fn is_installed(&self) -> bool {
        let is_temporary = cfg!(target_os = "macos")
            && (self.program.starts_with("/Volumes")
                || self.program.iter().any(|part| part == "AppTranslocation"));
        self.program.is_file() && !is_temporary
    }

    fn program_text(&self) -> String {
        self.program.to_string_lossy().into_owned()
    }

    fn from_json(entry: &Value) -> Self {
        let arguments = entry["args"].as_array().into_iter().flatten();
        Self {
            program: entry["command"].as_str().unwrap_or_default().into(),
            arguments: arguments
                .filter_map(|a| a.as_str().map(str::to_owned))
                .collect(),
        }
    }
}

fn claude_folder(home: &Path, configuration: &Path) -> PathBuf {
    let usual = configuration.join("Claude");
    if !cfg!(windows) {
        return usual;
    }
    // Windows gives an app from its store a folder of its own.
    let packages = fs::read_dir(home.join("AppData/Local/Packages"));
    let packages = packages.into_iter().flatten().flatten();
    let mut packages = packages.filter(|p| p.file_name().to_string_lossy().starts_with("Claude_"));
    let folder = packages.next().map(|p| p.path());
    let folder = folder.map(|p| p.join("LocalCache/Roaming/Claude"));
    folder.filter(|folder| folder.is_dir()).unwrap_or(usual)
}

/// An app does not get the search path of the terminal, so this also looks in the usual places.
fn find_claude_code(home: &Path) -> Option<PathBuf> {
    let search_path = env::var_os("PATH").unwrap_or_default();
    let usual = [
        home.join(".local/bin"),
        home.join(".claude/local"),
        home.join("AppData/Roaming/npm"),
        PathBuf::from("/opt/homebrew/bin"),
        PathBuf::from("/usr/local/bin"),
    ];
    let names: &[&str] = match cfg!(windows) {
        true => &["claude.exe", "claude.cmd"],
        false => &["claude"],
    };
    let folders = usual.into_iter().chain(env::split_paths(&search_path));
    let mut files = folders.flat_map(|folder| names.iter().map(move |name| folder.join(name)));
    files.find(|file| file.is_file())
}

fn run(program: &Path, arguments: &[String]) -> Result<(), FileProblem> {
    let mut command = Command::new(program);
    // Some installations need Node.js, which lies next to them.
    let folder = program.parent().map(Path::to_owned);
    let search_path = env::var_os("PATH").unwrap_or_default();
    let folders = folder.into_iter().chain(env::split_paths(&search_path));
    if let Ok(search_path) = env::join_paths(folders) {
        command.env("PATH", search_path);
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    let output = command.args(arguments).stdin(Stdio::null()).output()?;
    if output.status.success() {
        return Ok(());
    }
    let error = String::from_utf8_lossy(&output.stderr);
    eprintln!("{} failed: {error}", program.display());
    Err(FileProblem::Inaccessible)
}

/// A missing file is empty.
fn read(path: &Path) -> Result<String, FileProblem> {
    match fs::read(path) {
        Ok(content) => String::from_utf8(content).map_err(|_| FileProblem::Unreadable),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(String::new()),
        Err(_) => Err(FileProblem::Inaccessible),
    }
}

/// The file can be a link, and it can hold secrets that only the user may read.
fn write_configuration(path: &Path, content: &str) -> io::Result<()> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    let path = path.canonicalize().unwrap_or_else(|_| path.to_owned());
    write_file(&path, content.as_bytes())
}

fn parse_json(content: &str) -> Result<Map<String, Value>, FileProblem> {
    let content = content.trim_start_matches('\u{feff}');
    if content.trim().is_empty() {
        return Ok(Map::new());
    }
    serde_json::from_str(content).map_err(|_| FileProblem::Unreadable)
}

fn with_server_in_json(before: &str, server: Option<&Server>) -> Result<String, FileProblem> {
    let mut content = parse_json(before)?;
    if server.is_none() && !content.contains_key("mcpServers") {
        return Ok(before.to_owned());
    }
    let servers = content.entry("mcpServers").or_insert_with(|| json!({}));
    let servers = servers.as_object_mut().ok_or(FileProblem::Unreadable)?;
    match server {
        Some(server) => {
            let entry = json!({ "command": server.program_text(), "args": server.arguments });
            servers.insert(SERVER_NAME.to_owned(), entry);
        }
        // The plain `remove` would change the order.
        None => _ = servers.shift_remove(SERVER_NAME),
    }
    let text = serde_json::to_string_pretty(&content).map_err(|_| FileProblem::Invalid)?;
    Ok(text + "\n")
}

fn parse_toml(content: &str) -> Result<toml::Table, FileProblem> {
    content.parse().map_err(|_| FileProblem::Unreadable)
}

/// Changes only the lines of the own table, so that comments and order of the others stay.
fn with_server_in_toml(before: &str, server: Option<&Server>) -> Result<String, FileProblem> {
    let others = |content: &str| -> Result<toml::Table, FileProblem> {
        let mut table = parse_toml(content)?;
        if let Some(servers) = table.get_mut("mcp_servers").and_then(|s| s.as_table_mut()) {
            servers.remove(SERVER_NAME);
            if servers.is_empty() {
                table.remove("mcp_servers");
            }
        }
        Ok(table)
    };
    let mut is_own = false;
    let kept = before.split_inclusive('\n').filter(|line| {
        if line.trim_start().starts_with('[') {
            is_own = is_own_table(line);
        }
        !is_own
    });
    let mut after: String = kept.collect();
    if server.is_none() && after == before {
        return Ok(after);
    }
    let content_end = after.trim_end().len();
    after.truncate(content_end);
    if let Some(server) = server {
        let text = |text: &str| toml::Value::from(text).to_string();
        let arguments: Vec<_> = server.arguments.iter().map(|a| text(a)).collect();
        let gap = if after.is_empty() { "" } else { "\n\n" };
        after += &format!(
            "{gap}[mcp_servers.{SERVER_NAME}]\ncommand = {}\nargs = [{}]\n",
            text(&server.program_text()),
            arguments.join(", "),
        );
    } else if !after.is_empty() {
        after.push('\n');
    }
    // The same settings can be written in other ways, which the lines above do not know.
    let entry = parse_toml(&after)?;
    let entry = entry.get("mcp_servers").and_then(|s| s.get(SERVER_NAME));
    if others(&after)? != others(before)? || entry.is_some() != server.is_some() {
        return Err(FileProblem::Unreadable);
    }
    Ok(after)
}

/// Also a table inside the own one, such as `[mcp_servers.liftoff.env]`.
fn is_own_table(line: &str) -> bool {
    let name = line.trim().trim_start_matches('[');
    let name = name.split(']').next().unwrap_or_default();
    let mut parts = name.split('.').map(|part| part.trim().trim_matches('"'));
    parts.next() == Some("mcp_servers") && parts.next() == Some(SERVER_NAME)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::documents::tests::TestFolder;

    fn assistants(folder: &TestFolder) -> Assistants {
        let program = folder.file("liftoff");
        fs::write(&program, "").unwrap();
        Assistants {
            home: folder.file("home"),
            claude_folder: folder.file("home/Claude"),
            claude_code: None,
            server: Server {
                program,
                arguments: vec!["mcp".into(), "--airfoils".into(), "C:\\Own \"x\"".into()],
            },
        }
    }

    fn write(path: &Path, content: &str) {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, content).unwrap();
    }

    #[test]
    fn connecting_and_disconnecting_keeps_everything_else() {
        let json = "{\n  \"z\": 1,\n  \"mcpServers\": {\n    \"other\": {\n      \"command\": \"x\"\n    }\n  },\n  \"a\": true\n}\n";
        let toml = "# My settings\nmodel = \"x\" # fast\n\n[mcp_servers.other]\ncommand = \"y\"\n";
        for (assistant, before) in [
            (Assistant::Claude, json),
            (Assistant::Antigravity, json),
            (Assistant::GeminiCli, json),
            (Assistant::ChatGpt, toml),
        ] {
            let folder = TestFolder::new();
            let assistants = assistants(&folder);
            assert_eq!(assistants.connection(assistant), Connection::NotFound);
            let path = assistants.configuration_file(assistant);
            write(&path, before);
            assert_eq!(assistants.connection(assistant), Connection::NotConnected);

            assistants.connect(assistant).unwrap();
            assert_eq!(assistants.connection(assistant), Connection::Connected);
            let connected = fs::read_to_string(&path).unwrap();
            assistants.connect(assistant).unwrap();
            assert_eq!(fs::read_to_string(&path).unwrap(), connected);

            let moved = Assistants {
                server: Server {
                    program: "elsewhere".into(),
                    ..assistants.server.clone()
                },
                ..self::assistants(&folder)
            };
            assert_eq!(moved.connection(assistant), Connection::Outdated);

            assistants.disconnect(assistant).unwrap();
            assert_eq!(fs::read_to_string(&path).unwrap(), before);
        }
    }

    #[test]
    fn an_assistant_without_a_file_gets_one() {
        for assistant in [
            Assistant::Claude,
            Assistant::Antigravity,
            Assistant::ChatGpt,
        ] {
            let folder = TestFolder::new();
            let assistants = assistants(&folder);
            assistants.connect(assistant).unwrap();
            assert_eq!(assistants.connection(assistant), Connection::Connected);
        }
    }

    #[test]
    fn a_file_that_liftoff_does_not_understand_stays() {
        for (assistant, content) in [
            (Assistant::GeminiCli, "{ // a comment\n}"),
            (Assistant::Claude, "[]"),
            (Assistant::Claude, "{ \"mcpServers\": 1 }"),
            (Assistant::ChatGpt, "model = "),
            (
                Assistant::ChatGpt,
                "mcp_servers = { other = { command = \"x\" } }",
            ),
            (
                Assistant::ChatGpt,
                "[mcp_servers]\nliftoff = { command = \"x\" }",
            ),
            (
                Assistant::ChatGpt,
                "a = \"\"\"\n[mcp_servers.liftoff]\n\"\"\"",
            ),
        ] {
            let folder = TestFolder::new();
            let assistants = assistants(&folder);
            let path = assistants.configuration_file(assistant);
            write(&path, content);
            assert_eq!(assistants.connect(assistant), Err(FileProblem::Unreadable));
            assert_eq!(fs::read_to_string(&path).unwrap(), content);
        }
    }

    #[cfg(unix)]
    #[test]
    fn a_linked_file_stays_linked_and_private() {
        use std::os::unix::fs::{PermissionsExt, symlink};
        let folder = TestFolder::new();
        let assistants = assistants(&folder);
        let (real, path) = (
            folder.file("real.json"),
            assistants.configuration_file(Assistant::GeminiCli),
        );
        write(&real, "{}");
        fs::set_permissions(&real, fs::Permissions::from_mode(0o600)).unwrap();
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        symlink(&real, &path).unwrap();
        assistants.connect(Assistant::GeminiCli).unwrap();
        assert!(path.is_symlink());
        assert!(fs::read_to_string(&real).unwrap().contains("--airfoils"));
        assert_eq!(real.metadata().unwrap().permissions().mode() & 0o777, 0o600);
    }

    #[test]
    fn the_skill_goes_to_the_assistants_that_are_here() {
        let folder = TestFolder::new();
        let assistants = assistants(&folder);
        assert_eq!(assistants.skill_state(), SkillState::NotPossible);
        fs::create_dir_all(assistants.home.join(".claude")).unwrap();
        assert_eq!(assistants.skill_state(), SkillState::NotInstalled);
        assistants.install_skill().unwrap();
        assert_eq!(assistants.skill_state(), SkillState::Installed);

        fs::create_dir_all(assistants.home.join(".gemini")).unwrap();
        assert_eq!(assistants.skill_state(), SkillState::Outdated);
        assert!(!assistants.has_other_skill());
        assistants.install_skill().unwrap();
        let path = assistants
            .home
            .join(".agents/skills/liftoff-design/SKILL.md");
        fs::write(&path, "old").unwrap();
        assert!(assistants.has_other_skill());

        let own = path.with_file_name("own.md");
        fs::write(&own, "").unwrap();
        assistants.remove_skill().unwrap();
        assert_eq!(assistants.skill_state(), SkillState::NotInstalled);
        assert!(own.exists());
        assert!(
            !assistants
                .home
                .join(".claude/skills/liftoff-design")
                .exists()
        );
    }

    #[test]
    fn the_skill_has_the_header_that_assistants_read() {
        let header = format!("---\nname: {SKILL_NAME}\ndescription: ");
        assert!(SKILL.starts_with(&header));
        let description = SKILL.lines().nth(2).unwrap();
        assert!(description.len() < 1024);
    }
}
