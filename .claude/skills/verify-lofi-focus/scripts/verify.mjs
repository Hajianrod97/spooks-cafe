#!/usr/bin/env node
// A dependency-free W3C WebDriver client for the verification instance (see SKILL.md → Drive).
// It talks to the server the `webdriver` cargo feature opens inside the app, so every command
// acts on the real page and the real Rust backend.
import { appendFileSync, existsSync, mkdirSync, readFileSync, realpathSync, writeFileSync } from "node:fs";
import { execFileSync } from "node:child_process";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), "../../../..");
// Fixed, not overridable: `sql` must only ever read the verification run's database.
const RUN = `${ROOT}/.verify-run`;
const DB = `${RUN}/home/Library/Application Support/Lofi Focus/lofi-focus-dev.db`;
const SESSION_FILE = `${RUN}/session`;
const PORT_FILE = `${RUN}/port`;
const ELEMENT_KEY = "element-6066-11e4-a52e-4f735466cecf";
const KEYS = {
  Escape: "", Enter: "", Tab: "", Backspace: "", Space: " ",
  ArrowLeft: "", ArrowUp: "", ArrowRight: "", ArrowDown: "",
  Home: "", End: "",
};

// The port is chosen per run by launch.sh; without its file there is no run to talk to.
function base() {
  if (!existsSync(PORT_FILE)) throw new Error("no run is live (no .verify-run/port): run scripts/launch.sh");
  return `http://127.0.0.1:${readFileSync(PORT_FILE, "utf8").trim()}`;
}

async function wd(method, path, body) {
  const res = await fetch(base() + path, {
    method,
    headers: { "content-type": "application/json" },
    body: body === undefined ? undefined : JSON.stringify(body),
    signal: AbortSignal.timeout(15000),
  });
  const json = await res.json().catch(() => ({}));
  if (!res.ok) throw new Error(`${method} ${path} -> ${res.status} ${JSON.stringify(json.value ?? json)}`);
  return json.value;
}

async function session() {
  if (existsSync(SESSION_FILE)) return readFileSync(SESSION_FILE, "utf8").trim();
  const value = await wd("POST", "/session", { capabilities: { alwaysMatch: {} } });
  writeFileSync(SESSION_FILE, value.sessionId);
  return value.sessionId;
}

const exec = async (fn, arg) => {
  // The plugin can't return DOM nodes from a script, only JSON: so scripts tag nodes and return counts.
  return wd("POST", `/session/${await session()}/execute/sync`, { script: `return (${fn.toString()})(arguments[0])`, args: [arg] });
};

// Runs in the page. Matches by ARIA role and accessible name (aria-label, else the label's or the
// element's own text), by CSS, or by text; marks the visible matches with data-verify-hit.
// The tag on the last match is left in the page on purpose: one() can't get a node back from this
// script, so it asks WebDriver for [data-verify-hit] in a second call. The next find() clears it,
// and snap ignores it. Removing it here would break one().
function find(q) {
  const IMPLICIT = { button: "button", a: "link", select: "combobox", textarea: "textbox", dialog: "dialog", h1: "heading", h2: "heading", h3: "heading" };
  const INPUT = { radio: "radio", checkbox: "checkbox", range: "slider", number: "spinbutton", submit: "button", button: "button" };
  const roleOf = (e) => e.getAttribute("role") || (e.tagName === "INPUT" ? INPUT[e.type] || "textbox" : IMPLICIT[e.tagName.toLowerCase()]);
  const nameOf = (e) =>
    (e.getAttribute("aria-label") || (e.labels && e.labels[0] ? e.labels[0].textContent : "") || e.textContent || "").replace(/\s+/g, " ").trim();
  let els = [...document.querySelectorAll(q.css || "*")];
  if (q.role) els = els.filter((e) => roleOf(e) === q.role);
  if (q.name !== undefined) els = els.filter((e) => nameOf(e) === q.name);
  if (q.nameHas) els = els.filter((e) => nameOf(e).includes(q.nameHas));
  if (q.text) els = els.filter((e) => (e.textContent || "").includes(q.text));
  els = els.filter((e) => e.getClientRects().length > 0 && getComputedStyle(e).visibility !== "hidden");
  for (const e of document.querySelectorAll("[data-verify-hit]")) e.removeAttribute("data-verify-hit");
  for (const e of els) e.setAttribute("data-verify-hit", "");
  return els.length;
}

// Runs in the page. One line per interactive element: role "name" state.
function snapshot(scope) {
  const roots = scope ? [...document.querySelectorAll(scope)] : [document];
  const SEL = "button,a,input,select,textarea,dialog,h1,h2,h3,[role]";
  const lines = [];
  for (const root of roots) {
    for (const e of root.querySelectorAll(SEL)) {
      if (!e.getClientRects().length) continue;
      const tag = e.tagName.toLowerCase();
      const role = e.getAttribute("role") || (tag === "input" ? ({ radio: "radio", checkbox: "checkbox", range: "slider", number: "spinbutton" }[e.type] || "textbox") : ({ a: "link", select: "combobox", textarea: "textbox", h1: "heading", h2: "heading", h3: "heading" }[tag] || tag));
      const name = (e.getAttribute("aria-label") || (e.labels && e.labels[0] ? e.labels[0].textContent : "") || e.textContent || "").replace(/\s+/g, " ").trim().slice(0, 70);
      const state = [];
      if (e.checked) state.push("checked");
      if (e.disabled) state.push("disabled");
      if (tag === "dialog" && e.open) state.push("open");
      for (const a of ["aria-pressed", "aria-selected", "aria-expanded"]) if (e.getAttribute(a) === "true") state.push(a.slice(5));
      if (["textbox", "spinbutton", "combobox", "slider"].includes(role) && e.value !== undefined && tag !== "button") state.push(`value=${JSON.stringify(e.value)}`);
      lines.push(`${role} ${JSON.stringify(name)}${state.length ? " " + state.join(" ") : ""}`);
    }
  }
  return lines.join("\n");
}

// Runs in the page, after one() has matched exactly one element. It reads that element through the
// data-verify-hit tag because the plugin can't take a DOM node as a script argument, only JSON.
// Values are JSON-quoted so a quote or newline in an aria-label still leaves one line per attribute.
export function attributes() {
  const el = document.querySelector("[data-verify-hit]");
  const lines = [...el.attributes].filter((a) => a.name !== "data-verify-hit").map((a) => `${a.name}=${JSON.stringify(a.value)}`);
  return lines.length ? lines.join("\n") : "(no attributes)";
}

// Runs in the page, before a screenshot. A page WebKit calls hidden (the app isn't frontmost,
// e.g. the terminal is on top) runs no animation frames, so a fade-in that starts at opacity 0
// (`chalk-in` on the Menu board) stays on frame 0 and the shot comes out empty while `snap` reads
// the rows (#26). finish() jumps an animation to its end state without needing a frame.
// Infinite animations (Spook's idle loops) are skipped: finish() throws on them and they have
// no end state to show.
function settle() {
  let settled = 0;
  for (const a of document.getAnimations()) {
    if (a.playState === "finished" || !Number.isFinite(a.effect?.getComputedTiming().endTime)) continue;
    a.finish();
    settled++;
  }
  return { hidden: document.visibilityState === "hidden", settled };
}

function parse(argv) {
  const q = {}, flags = {}, rest = [];
  const WITH_VALUE = { "--role": "role", "--name": "name", "--name-has": "nameHas", "--css": "css", "--text": "text" };
  for (let i = 0; i < argv.length; i++) {
    const a = argv[i];
    if (WITH_VALUE[a]) q[WITH_VALUE[a]] = argv[++i];
    else if (a === "--timeout") flags.timeout = Number(argv[++i]);
    else if (a === "--gone" || a === "--append") flags[a.slice(2)] = true;
    else if (a.startsWith("--")) throw new Error(`unknown flag ${a}`);
    else rest.push(a);
  }
  return { q, flags, rest };
}

function checkQuery(q) {
  if (!q.css && !q.role && !q.name && !q.nameHas) throw new Error("give --role/--name/--name-has or --css (--text alone would match every ancestor)");
}

async function one(q) {
  checkQuery(q);
  const n = await exec(find, q);
  if (n !== 1) throw new Error(`expected exactly 1 match for ${JSON.stringify(q)}, got ${n} (use 'snap' to see what is on screen)`);
  const [el] = await wd("POST", `/session/${await session()}/elements`, { using: "css selector", value: "[data-verify-hit]" });
  return el[ELEMENT_KEY];
}

function log(cmd, args, result) {
  if (!process.env.VERIFY_LOG) return;
  mkdirSync(dirname(resolve(process.env.VERIFY_LOG)), { recursive: true });
  const shown = String(result ?? "").split("\n").slice(0, 60).join("\n");
  appendFileSync(process.env.VERIFY_LOG, `[${new Date().toISOString()}] ${cmd} ${args.join(" ")}${shown ? `\n${shown}` : ""}\n`);
}

async function main() {
  const [cmd, ...argv] = process.argv.slice(2);
  const { q, flags, rest } = parse(argv);
  let out = "";
  switch (cmd) {
    case "click":
      await wd("POST", `/session/${await session()}/element/${await one(q)}/click`, {});
      break;
    case "text":
      out = await wd("GET", `/session/${await session()}/element/${await one(q)}/text`);
      break;
    case "type": {
      const el = await one(q);
      if (!flags.append) await wd("POST", `/session/${await session()}/element/${el}/clear`, {});
      await wd("POST", `/session/${await session()}/element/${el}/value`, { text: rest.join(" ") });
      break;
    }
    case "key": {
      const key = KEYS[rest[0]] ?? rest[0];
      if (!key) throw new Error(`usage: key <${Object.keys(KEYS).join("|")}|single character>`);
      const actions = [{ type: "key", id: "kb", actions: [{ type: "keyDown", value: key }, { type: "keyUp", value: key }] }];
      await wd("POST", `/session/${await session()}/actions`, { actions });
      break;
    }
    case "attrs":
      await one(q);
      out = await exec(attributes);
      break;
    case "count":
      checkQuery(q);
      out = String(await exec(find, q));
      break;
    case "wait": {
      checkQuery(q);
      const timeout = flags.timeout ?? 30;
      const end = Date.now() + timeout * 1000;
      let last = "";
      for (;;) {
        // Errors while the app is still starting, or the page is reloading, just mean "not yet".
        try {
          const n = await exec(find, q);
          if (flags.gone ? n === 0 : n > 0) break;
          last = `${n} matches`;
        } catch (e) {
          last = String(e.message ?? e);
        }
        if (Date.now() > end) throw new Error(`timed out after ${timeout}s waiting for ${flags.gone ? "no " : ""}${JSON.stringify(q)} (last: ${last})`);
        await new Promise((r) => setTimeout(r, 250));
      }
      break;
    }
    case "snap":
      out = await exec(snapshot, q.css ?? null);
      break;
    case "shot": {
      if (!rest[0]) throw new Error("usage: shot <file.png>");
      mkdirSync(dirname(resolve(rest[0])), { recursive: true });
      const { hidden, settled } = await exec(settle);
      const png = await wd("GET", `/session/${await session()}/screenshot`);
      writeFileSync(rest[0], Buffer.from(png, "base64"));
      out = `wrote ${rest[0]}\nsettled ${settled} animation(s)`;
      if (hidden) out += "\nwarning: page is hidden (app not frontmost): it runs no animation frames, so finite animations were finished before the shot; anything else that waits on a frame may be stale";
      break;
    }
    case "reload":
      await wd("POST", `/session/${await session()}/refresh`, {});
      await new Promise((r) => setTimeout(r, 800));
      break;
    case "sql": {
      if (!rest[0]) throw new Error("usage: sql '<select ...>'");
      const query = rest.join(" ");
      // A leading "." is a sqlite3 shell command (.shell, .backup, .output ...), not SQL.
      if (query.trimStart().startsWith(".")) throw new Error("sql takes one SELECT; sqlite3 dot-commands are refused");
      if (!existsSync(DB)) throw new Error(`no verification database at ${DB}: is a run live?`);
      // This is a second view of the app's effects, never a way to change them. -readonly only
      // protects this one connection: the sqlite3 tool's own dot-commands and file functions
      // (.shell, .backup, writefile()) still ran with it, so -safe turns those off too. An
      // sqlite3 too old to know -safe errors out here rather than running unprotected.
      try {
        out = execFileSync("sqlite3", ["-readonly", "-safe", "-header", "-column", DB, query], { encoding: "utf8", stdio: ["ignore", "pipe", "pipe"] }).trimEnd();
      } catch (e) {
        throw new Error(String(e.stderr ?? e.message).trim());
      }
      break;
    }
    default:
      throw new Error("usage: verify.mjs click|type|key|text|attrs|count|wait|snap|shot|reload|sql  (see SKILL.md → Drive)");
  }
  if (out) console.log(out);
  log(cmd, argv, out);
}

// Only when run as a script: tests import attributes() without starting the CLI. realpath on both
// sides so a relative or symlinked path to this file still counts as running it.
if (realpathSync(process.argv[1]) === realpathSync(fileURLToPath(import.meta.url))) {
  main().catch((e) => {
    console.error(`verify: ${e.message}`);
    log("ERROR", process.argv.slice(2), e.message);
    process.exit(1);
  });
}
