// Installs the Windows setup like a user, starts the app and looks at it. Only for a computer that is thrown away
// afterwards, such as a runner of GitHub, because it writes to the folders of the user.
//
//   node tools/release/test_windows_setup.mjs <setup.exe> <folder for the pictures>
//
// At the end it updates the published version to this one. For that it takes the place of github.com on this computer,
// so the update is tested before it is published. Needs the signature of the setup next to it.
//
// Uses the debugging port of WebView2 to read the page. Needs no packages.
import { execFileSync, spawn, spawnSync } from "node:child_process";
import { appendFileSync, cpSync, existsSync, mkdirSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { createServer } from "node:https";
import { basename, join, resolve } from "node:path";
import { setTimeout as sleep } from "node:timers/promises";

const [setup, pictures] = process.argv.slice(2).map((path) => resolve(path));
const PORT = 9222;
const SHIPPED_AIRFOILS = 2314;
const MAX_START_SECONDS = 20;
const MAX_SEARCH_SECONDS = 20;
const MAX_UPDATE_SECONDS = 180;
const LATEST = "/lift-off/liftoff-next/releases/latest/download";

const program = join(process.env.LOCALAPPDATA, "Liftoff");
const app = join(program, "liftoff-desktop.exe");
const commandLine = join(program, "liftoff.exe");
const data = join(process.env.APPDATA, "ch.idev.liftoff");
const oldModels = join(process.env.APPDATA, "LiftOff", "Models");
const documents = powershell("[Environment]::GetFolderPath('MyDocuments')");
const ownModel = join(documents, "Liftoff", "Setup test.liftoff");
const vTailModel = join(documents, "Liftoff", "V-tail test.liftoff");
const ownAirfoil = join(data, "airfoils", "Setup test.liftoff");
/** At the start, the hidden page of the model already has the name of a sample. */
const isModelOpen = `!document.getElementById("model").hidden && document.getElementById("title").value === "ASW 15B"`;
const results = [];

function powershell(script) {
  return execFileSync("powershell", ["-NoProfile", "-Command", script], { encoding: "utf8" }).trim();
}

function check(name, isOk, detail = "") {
  results.push({ name, isOk, detail });
  console.log(`${isOk ? "ok    " : "FAILED"} ${name}${detail && ` (${detail})`}`);
}

/** Something that could not be tested, so that the result does not look better than it is. */
function skip(name, reason) {
  results.push({ name, isOk: undefined, detail: `not tested, ${reason}` });
  console.log(`-      ${name} (not tested, ${reason})`);
}

function run(file, args) {
  // The uninstaller takes everything after _?= as the folder, without quotes.
  return spawnSync(file, args, { windowsVerbatimArguments: true, timeout: 180_000 }).status;
}

function screenshot(name) {
  powershell(`Add-Type -AssemblyName System.Windows.Forms, System.Drawing
    $b = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
    $i = New-Object System.Drawing.Bitmap $b.Width, $b.Height
    [System.Drawing.Graphics]::FromImage($i).CopyFromScreen($b.Location, [System.Drawing.Point]::Empty, $b.Size)
    $i.Save('${join(pictures, `${name}.png`)}')`);
}

/** Saves with the suggested name. Without the keyboard, because other windows of the runner may lie on top. */
function confirmSaving() {
  const script = join(pictures, "..", "confirm-saving.ps1");
  writeFileSync(script, `Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
using System.Text;
public static class SaveDialog {
  delegate bool Visit(IntPtr window, IntPtr data);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern IntPtr FindWindow(string type, string title);
  [DllImport("user32.dll")] static extern bool EnumChildWindows(IntPtr parent, Visit visit, IntPtr data);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetClassName(IntPtr window, StringBuilder name, int size);
  [DllImport("user32.dll")] static extern int GetDlgCtrlID(IntPtr window);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern IntPtr SendMessage(IntPtr window, uint message, IntPtr size, StringBuilder text);
  [DllImport("user32.dll")] static extern bool PostMessage(IntPtr window, uint message, IntPtr w, IntPtr l);
  const uint GetText = 0x000D, Click = 0x00F5;

  static string Read(IntPtr edit) {
    var text = new StringBuilder(1024);
    SendMessage(edit, GetText, (IntPtr)text.Capacity, text);
    return text.ToString();
  }

  static IntPtr Find(IntPtr dialog, string type, int id) {
    IntPtr found = IntPtr.Zero;
    EnumChildWindows(dialog, (window, _) => {
      var name = new StringBuilder(64);
      GetClassName(window, name, name.Capacity);
      if (name.ToString() != type || GetDlgCtrlID(window) != id) return true;
      found = window;
      return false;
    }, IntPtr.Zero);
    return found;
  }

  public static bool Save(IntPtr dialog) {
    IntPtr edit = Find(dialog, "Edit", 1001), button = Find(dialog, "Button", 1);
    // The suggested name appears a moment after the dialog.
    if (edit == IntPtr.Zero || button == IntPtr.Zero || Read(edit) == "") return false;
    System.Threading.Thread.Sleep(1000);
    return PostMessage(button, Click, IntPtr.Zero, IntPtr.Zero);
  }
}
'@
for ($i = 0; $i -lt 40; $i++) {
  Start-Sleep -Milliseconds 500
  if ([SaveDialog]::Save([SaveDialog]::FindWindow('#32770', 'Save As'))) { exit 0 }
}
exit 1
`);
  const { status, stderr } = spawnSync("powershell", ["-NoProfile", "-ExecutionPolicy", "Bypass", "-File", script], { encoding: "utf8" });
  if (status !== 0) console.log(`The save dialog did not open. ${stderr}`);
}

function countFiles(folder) {
  return existsSync(folder) ? readdirSync(folder, { recursive: true }).filter((f) => f.endsWith(".liftoff")).length : 0;
}

/** The main window of the app, as WebView2 shows it. */
class Page {
  #socket;
  #answers = new Map();
  #id = 0;

  static async connect(seconds) {
    const end = Date.now() + seconds * 1000;
    while (Date.now() < end) {
      const pages = await fetch(`http://127.0.0.1:${PORT}/json/list`).then((r) => r.json()).catch(() => []);
      const main = pages.find(({ type, title }) => type === "page" && title.startsWith("Liftoff"));
      if (main) {
        const page = new Page();
        page.#socket = new WebSocket(main.webSocketDebuggerUrl);
        page.#socket.onmessage = ({ data }) => {
          const { id, result } = JSON.parse(data);
          page.#answers.get(id)?.(result);
        };
        await new Promise((done, failed) => {
          page.#socket.onopen = done;
          page.#socket.onerror = failed;
        });
        return page;
      }
      await sleep(100);
    }
    throw new Error("The window did not open.");
  }

  #send(method, params = {}) {
    const id = ++this.#id;
    this.#socket.send(JSON.stringify({ id, method, params }));
    const answer = new Promise((done) => this.#answers.set(id, done));
    const limit = sleep(10_000, undefined, { ref: false }).then(() => Promise.reject(new Error("The page hangs.")));
    return Promise.race([answer, limit]);
  }

  async read(expression) {
    return (await this.#send("Runtime.evaluate", { expression, returnByValue: true })).result?.value;
  }

  /** Seconds until the expression is true, `undefined` if it never is. */
  async waitFor(expression, seconds) {
    const start = Date.now();
    while (Date.now() - start < seconds * 1000) {
      if (await this.read(expression)) return (Date.now() - start) / 1000;
      await sleep(100);
    }
    return undefined;
  }

  async picture(name) {
    const { data } = await this.#send("Page.captureScreenshot", { format: "png" });
    writeFileSync(join(pictures, `${name}.png`), Buffer.from(data, "base64"));
  }
}

/** WebView2 ignores its environment variable if the app runs as administrator, as on the runners of GitHub. */
function openDebuggingPort() {
  const key = "HKLM\\Software\\Policies\\Microsoft\\Edge\\WebView2\\AdditionalBrowserArguments";
  execFileSync("reg", ["add", key, "/v", "liftoff-desktop.exe", "/d", `--remote-debugging-port=${PORT}`, "/f"]);
}

/** Stops the app also if a check in between fails. */
async function withApp(command, args, look) {
  const start = Date.now();
  spawn(command, args, { detached: true, stdio: "ignore", windowsVerbatimArguments: true });
  try {
    const page = await Page.connect(MAX_START_SECONDS);
    await look(page, () => ((Date.now() - start) / 1000).toFixed(1));
    check("The app still runs", isRunning());
  } catch (error) {
    screenshot(`error-${results.length}`);
    throw error;
  } finally {
    spawnSync("taskkill", ["/IM", "liftoff-desktop.exe", "/T", "/F"]);
    await sleep(2000);
  }
}

function isRunning() {
  return spawnSync("tasklist", ["/FI", "IMAGENAME eq liftoff-desktop.exe"], { encoding: "utf8" }).stdout.includes("liftoff-desktop");
}

async function step(name, action) {
  console.log(`\n${name}`);
  try {
    await action();
  } catch (error) {
    check(name, false, error.message);
  }
}

function installedVersion() {
  return powershell(`if (Test-Path '${app}') { (Get-Item '${app}').VersionInfo.ProductVersion }`);
}

async function download(path) {
  const answer = await fetch(`https://github.com${LATEST}/${path}`);
  if (!answer.ok) throw new Error(`${path}: ${answer.status}`);
  return Buffer.from(await answer.arrayBuffer());
}

/** Answers for github.com on this computer with a release that only has this setup. */
async function startReleaseServer(version) {
  const certificate = join(pictures, "..", "github.pfx");
  powershell(`$c = New-SelfSignedCertificate -DnsName github.com -CertStoreLocation Cert:\\LocalMachine\\My
    $p = ConvertTo-SecureString test -AsPlainText -Force
    Export-PfxCertificate -Cert $c -FilePath '${certificate}' -Password $p | Out-Null
    Import-PfxCertificate -FilePath '${certificate}' -Password $p -CertStoreLocation Cert:\\LocalMachine\\Root | Out-Null`);
  const changes = Object.fromEntries(
    ["de", "en"].map((language) => {
      const file = `docs/releases/${version}.${language}.md`;
      return [language, existsSync(file) ? readFileSync(file, "utf8") : ""];
    }),
  );
  const url = `https://github.com/lift-off/liftoff-next/releases/download/v${version}/${basename(setup)}`;
  const signature = readFileSync(`${setup}.sig`, "utf8").trim();
  const files = {
    [`${LATEST}/latest.json`]: JSON.stringify({ version, changes, platforms: { "windows-x86_64": { url, signature } } }),
    [new URL(url).pathname]: readFileSync(setup),
  };
  const server = createServer({ pfx: readFileSync(certificate), passphrase: "test" }, ({ url }, answer) => {
    const content = files[url];
    answer.writeHead(content ? 200 : 404, { "content-length": Buffer.byteLength(content ?? "") }).end(content);
  });
  await new Promise((done, failed) => server.once("error", failed).listen(443, done));
  appendFileSync(join(process.env.SystemRoot, "System32", "drivers", "etc", "hosts"), "\r\n127.0.0.1 github.com\r\n::1 github.com\r\n");
  spawnSync("ipconfig", ["/flushdns"]);
  return server;
}

function install() {
  check("The setup ends without an error", run(setup, ["/S"]) === 0);
  check("The app is installed", existsSync(app));
  const count = countFiles(join(program, "airfoils"));
  check("All airfoils are installed", count === SHIPPED_AIRFOILS, `${count}`);
  const found = spawnSync(commandLine, ["airfoils", "search", "JX-GT3-100"], { encoding: "utf8" });
  check("The command line finds the airfoils", found.status === 0 && found.stdout.includes("JX-GT3-100"), found.stderr ?? "");
}

mkdirSync(pictures, { recursive: true });
openDebuggingPort();
cpSync("src/shared/adapters/tests/legacy_models", oldModels, { recursive: true });
const oldNames = readdirSync(oldModels).filter((name) => name.endsWith(".mdl"));

await step("The setup shows its first page", async () => {
  powershell("(New-Object -ComObject Shell.Application).MinimizeAll()");
  const process = spawn(setup, [], { stdio: "ignore" });
  await sleep(6000);
  screenshot("1-setup");
  check("The setup is open", process.exitCode === null);
  spawnSync("taskkill", ["/PID", `${process.pid}`, "/T", "/F"]);
  await sleep(1000);
});

await step("Install", install);

await step("First start with models of the old Liftoff", () =>
  withApp(app, [], async (page, seconds) => {
    check("The window opens", true, `${seconds()} s`);
    check("The welcome page is there", (await page.waitFor(`document.getElementById("old-choice") !== null`, 10)) !== undefined, `${seconds()} s`);
    const isFound = (await page.waitFor(`document.querySelector("#old-choice.is-found") !== null`, MAX_SEARCH_SECONDS)) !== undefined;
    check("The old models are found", isFound, `${seconds()} s after the start`);
    screenshot("2-first-start");
    await page.read(`document.getElementById("old-choice").click()`);
    await page.waitFor(`document.querySelector(".welcome-box.found") !== null`, 10);
    await page.picture("3-old-models");
    const text = (await page.read("document.body.innerText")) ?? "";
    const missing = oldNames.map((name) => name.slice(0, -4).trim()).filter((name) => !text.includes(name));
    check("The old models are listed", missing.length === 0, missing.join(", ") || `${oldNames.length}`);
  }),
);

await step("Open a model with a double click", () => {
  mkdirSync(join(documents, "Liftoff"), { recursive: true });
  cpSync("src/shared/use-cases/samples/asw-15b.liftoff", ownModel);
  return withApp("cmd", ["/c", "start", '""', `"${ownModel}"`], async (page) => {
    const wait = await page.waitFor(isModelOpen, 30);
    await sleep(1000);
    await page.picture("4-model");
    check("The model opens", wait !== undefined);
    check("The model is drawn", await page.read(`document.querySelectorAll("#model-3d *").length > 20`));
  });
});

await step("Test flight and plan in full size", () =>
  withApp("cmd", ["/c", "start", '""', `"${ownModel}"`], async (page) => {
    await page.waitFor(isModelOpen, 30);
    await page.read(`[...document.querySelectorAll("#views button")].find((b) => /Test flight|Probeflug/.test(b.textContent)).click()`);
    const verdict = `document.querySelector("#verdict h2")?.textContent`;
    const wait = await page.waitFor(`${verdict} && document.querySelector("#flight .path") !== null`, 30);
    check("The model flies", wait !== undefined, wait === undefined ? "" : `${await page.read(verdict)}, after ${wait.toFixed(1)} s`);
    await sleep(3000);
    await page.picture("5-test-flight");
    // Far too much weight in the tail.
    await page.read(`{
      const slider = document.querySelector("#flight-inputs input[type=range]");
      slider.value = slider.max;
      slider.dispatchEvent(new Event("input", { bubbles: true }));
      slider.dispatchEvent(new Event("change", { bubbles: true }));
    }`);
    const hasCrashed = await page.waitFor(`document.querySelector("#flight .scene")?.childElementCount > 0`, 40);
    await sleep(1500);
    await page.picture("6-crash");
    check("A tail-heavy model crashes", hasCrashed !== undefined, await page.read(verdict));

    await page.read(`document.getElementById("show-reports").click()`);
    await page.waitFor(`document.querySelector("#reports [aria-pressed]") !== null`, 10);
    await page.read(`[...document.querySelectorAll("#reports [aria-pressed]")].find((b) => b.textContent.startsWith("Plan")).click()`);
    await page.waitFor(`document.querySelectorAll(".plan-files button").length === 4`, 10);
    await page.picture("7-plan");
    const formats = [["Plan full size.pdf", "%PDF"], ["Plan full size A4.pdf", "%PDF"], ["Airfoil templates.pdf", "%PDF"], ["Plan.dxf", "0"]];
    for (const [i, [name, start]] of formats.entries()) {
      const file = join(documents, `ASW 15B ${name}`);
      await page.read(`document.querySelectorAll(".plan-files button")[${i}].click()`);
      confirmSaving();
      for (let tries = 0; tries < 20 && !existsSync(file); tries++) await sleep(500);
      const isWritten = existsSync(file) && readFileSync(file, "latin1").trimStart().startsWith(start);
      check(`The plan is saved: ${basename(file)}`, isWritten, isWritten ? `${Math.round(readFileSync(file).length / 1024)} KB` : "");
    }
  }),
);

await step("Build the spar", () =>
  withApp("cmd", ["/c", "start", '""', `"${ownModel}"`], async (page) => {
    await page.waitFor(isModelOpen, 30);
    await page.read(`[...document.querySelectorAll("#views button")].find((b) => /Spar|Holm/.test(b.textContent)).click()`);
    const isReady = (await page.waitFor(`document.querySelector(".build-spar button") !== null`, 30)) !== undefined;
    await page.read(`document.querySelector(".build-spar button").click()`);
    const lay = `document.querySelector('#spar-build [data-key="lay"]')`;
    check("The list of the rovings opens", isReady && (await page.waitFor(`${lay} !== null`, 10)) !== undefined);
    for (let i = 0; i < 2; i++) {
      await page.read(`${lay}.click()`);
      await sleep(1000);
    }
    await page.picture("8-build-spar");
    const laid = () => JSON.parse(readFileSync(ownModel, "utf8")).variants[0].sparBuild?.leftUpperLaidMm?.length ?? 0;
    for (let tries = 0; tries < 20 && laid() < 2; tries++) await sleep(500);
    check("The laid rovings are saved by themselves", laid() === 2, `${laid()} of 2`);
  }),
);

await step("Change to a V-tail", () => {
  cpSync("src/shared/use-cases/samples/asw-15b.liftoff", vTailModel);
  return withApp("cmd", ["/c", "start", '""', `"${vTailModel}"`], async (page) => {
    await page.waitFor(isModelOpen, 30);
    const click = (area, text) => page.read(`[...document.querySelectorAll("${area} button")].find((b) => ${text}.test(b.textContent)).click()`);
    await click("#next-steps", "/Adjust the tail|Leitwerk anpassen/");
    await page.waitFor(`/V-tail|V-Leitwerk/.test(document.getElementById("inspector").textContent)`, 10);
    await click("#inspector", "/^(V-tail|V-Leitwerk)$/");
    const isCalculated = await page.waitFor(`/Opening angle|Öffnungswinkel/.test(document.getElementById("inspector").textContent)`, 10);
    check("The V-tail can be chosen", isCalculated !== undefined);
    await sleep(1500);
    await page.picture("9-v-tail");
    await page.read(`document.getElementById("save").click()`);
    const read = () => JSON.parse(readFileSync(vTailModel, "utf8"));
    for (let tries = 0; tries < 20 && read().formatVersion !== 2; tries++) await sleep(500);
    const angle = read().variants[0].horizontalTail.vTail?.openingAngleDegrees;
    check("The V-tail is saved", read().formatVersion === 2 && angle === 105, `${angle}°`);
    const calculated = spawnSync(commandLine, ["models", "calculate", vTailModel, "--json"], { encoding: "utf8" });
    check("The command line calculates the V-tail", calculated.status === 0 && calculated.stdout.includes("vTail"), calculated.stderr ?? "");
  });
});

await step("Install again over the app", async () => {
  mkdirSync(join(data, "airfoils"), { recursive: true });
  cpSync(ownModel, ownAirfoil);
  // An assistant can still run the old command line.
  const assistant = spawn(commandLine, ["mcp"], { stdio: ["pipe", "ignore", "ignore"] });
  await sleep(2000);
  check("The server for assistants runs", assistant.exitCode === null);
  install();
  assistant.kill();
  await sleep(1000);
  check("Own files stay", existsSync(ownModel) && existsSync(ownAirfoil));
});

await step("Uninstall", () => {
  run(join(program, "uninstall.exe"), ["/S", `_?=${program}`]);
  check("The app is gone", !existsSync(app) && countFiles(program) === 0);
  check("Own models and airfoils stay", existsSync(ownModel) && existsSync(ownAirfoil));
  check("The settings stay", existsSync(join(data, "settings.json")));
  check("The files of the old Liftoff stay", readdirSync(oldModels).filter((name) => name.endsWith(".mdl")).length === oldNames.length);
});

await step("Update the published version to this one", async () => {
  const name = "The app updates itself";
  const version = /^version = "(.+)"/m.exec(readFileSync("Cargo.toml", "utf8"))[1];
  const published = JSON.parse(await download("latest.json")).version;
  if (published === version) return skip(name, `${version} is already published`);
  if (!existsSync(`${setup}.sig`)) return skip(name, "the setup has no signature");
  const oldSetup = join(pictures, "..", "published-setup.exe");
  writeFileSync(oldSetup, await download("Liftoff-setup.exe"));
  // Otherwise the app remembers that it has already looked for an update today.
  rmSync(join(data, "settings.json"));
  check("The published version is installed", run(oldSetup, ["/S"]) === 0 && installedVersion() === published, published);
  const server = await startReleaseServer(version);
  try {
    await withApp("cmd", ["/c", "start", '""', `"${ownModel}"`], async (page) => {
      const button = `document.querySelector(".update-card:not([hidden]) .primary")`;
      const isOffered = (await page.waitFor(`${button} !== null`, 30)) !== undefined;
      await page.picture("10-update-offered");
      check("The app offers the update", isOffered, version);
      await page.read(`${button}.click()`);
      const end = Date.now() + MAX_UPDATE_SECONDS * 1000;
      while (installedVersion() !== version && Date.now() < end) await sleep(1000);
      check("The update is installed", installedVersion() === version, installedVersion());
      const updated = await Page.connect(60);
      await updated.waitFor(`document.getElementById("title").value !== ""`, 30);
      await updated.picture("11-updated");
      check(name, true, `${published} to ${version}, starts again`);
    });
  } finally {
    server.close();
    server.closeAllConnections();
  }
  check("Own files stay after the update", existsSync(ownModel) && existsSync(ownAirfoil));
});

const failed = results.filter(({ isOk }) => isOk === false);
const table = results.map(({ name, isOk, detail }) => `| ${isOk === undefined ? "➖" : isOk ? "✅" : "❌"} | ${name} | ${detail} |`);
const summary = ["| | Check | |", "|---|---|---|", ...table].join("\n");
writeFileSync(join(pictures, "result.md"), `${summary}\n`);
if (process.env.GITHUB_STEP_SUMMARY) writeFileSync(process.env.GITHUB_STEP_SUMMARY, `${summary}\n`, { flag: "a" });
console.log(`\n${results.filter(({ isOk }) => isOk).length} of ${results.length} checks passed`);
process.exit(failed.length > 0 ? 1 : 0);
