// Collect license declarations and bundled license texts without absolute paths.
import { execFileSync } from "node:child_process";
import {
  readdirSync,
  readFileSync,
  writeFileSync,
  statSync,
  realpathSync,
} from "node:fs";
import { join, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import { createHash } from "node:crypto";

const licenseDir = fileURLToPath(new URL("../../licenses/", import.meta.url));
const readNotice = (file) =>
  readFileSync(join(licenseDir, file), "utf8").trim();
const fallback = JSON.parse(readNotice("fallback.json"));
export function notices(target, dir) {
  const data = JSON.parse(
    execFileSync(
      "cargo",
      [
        "metadata",
        "--format-version=1",
        "--locked",
        "--filter-platform",
        target,
      ],
      { encoding: "utf8", maxBuffer: 64 * 1024 * 1024 },
    ),
  );
  const rows = [],
    texts = [],
    seen = new Map();
  function record(name, version, license, contents, source) {
    const ids = [];
    for (const raw of contents) {
      const text = raw.trim();
      if (!text) continue;
      if (!seen.has(text)) {
        seen.set(text, texts.length);
        texts.push(text);
      }
      if (!ids.includes(seen.get(text))) ids.push(seen.get(text));
    }
    if (!ids.length || !license)
      throw Error("Missing dependency license: " + name + "@" + version);
    rows.push({ name, version, license, ids, source });
  }
  function add(name, version, license, path, source) {
    const files = readdirSync(path)
      .filter((n) =>
        /^(licen[cs]e|notice|copying|copyright|unlicense)([.-]|$)/i.test(n),
      )
      .sort()
      .map((f) => join(path, f))
      .filter((f) => statSync(f).isFile());
    const contents = files.map((f) => readFileSync(f, "utf8"));
    const entry = fallback[name + "@" + version];
    if (entry) {
      if (entry.license !== license) throw Error("Changed license: " + name);
      contents.push(...entry.files.map(readNotice));
      source += " · " + entry.source;
    }
    record(name, version, license, contents, source);
  }
  if (target.includes("windows")) {
    const loader = JSON.parse(readNotice("loader.json"));
    const pkg = data.packages.find((p) => p.name === "webview2-com-sys");
    if (pkg && target.startsWith("x86_64-")) {
      const bytes = readFileSync(
        join(dirname(pkg.manifest_path), "x64", "WebView2Loader.dll"),
      );
      if (createHash("sha256").update(bytes).digest("hex") !== loader.sha256)
        throw Error("Review WebView2Loader.dll notices");
      record(
        "WebView2Loader.dll",
        loader.version,
        "Microsoft WebView2 SDK",
        ["WebView2-LICENSE.txt", "WebView2-NOTICE.txt"].map(readNotice),
        loader.source,
      );
    }
  }
  const graph = new Map(
    data.resolve.nodes.map((n) => [
      n.id,
      n.deps
        .filter((dep) => dep.dep_kinds.some((d) => d.kind !== "dev"))
        .map((d) => d.pkg),
    ]),
  );
  const included = new Set(data.workspace_members);
  for (const id of included)
    for (const dep of graph.get(id) || []) included.add(dep);
  for (const p of data.packages)
    if (p.source && included.has(p.id))
      add(
        p.name,
        p.version,
        p.license,
        dirname(p.manifest_path),
        "https://crates.io/crates/" + p.name + "/" + p.version + "/download",
      );
  const npm = new Set();
  function visit(path) {
    const pkg = JSON.parse(readFileSync(join(path, "package.json"), "utf8"));
    const key = pkg.name + "@" + pkg.version;
    if (npm.has(key)) return;
    npm.add(key);
    if (pkg.name !== "coffeewake-desktop")
      add(
        pkg.name,
        pkg.version,
        pkg.license,
        path,
        "https://www.npmjs.com/package/" + pkg.name + "/v/" + pkg.version,
      );
    for (const dep of Object.keys(pkg.dependencies || {})) {
      let parent = path;
      while (
        !readdirPossible(join(parent, "node_modules", dep, "package.json"))
      ) {
        if (parent === dirname(parent)) throw Error("Missing " + dep);
        parent = dirname(parent);
      }
      visit(realpathSync(join(parent, "node_modules", dep)));
    }
  }
  function readdirPossible(f) {
    return statSync(f, { throwIfNoEntry: false })?.isFile();
  }
  visit(process.cwd());
  rows.sort((a, b) => a.name.localeCompare(b.name, "en"));
  const lines = [
    "Coffeewake · Third-party notices / Üçüncü taraf bildirimleri",
    target,
    "",
    "Package sources / Paket kaynakları",
    ...rows.map(
      (r) =>
        r.name +
        " " +
        r.version +
        " · " +
        r.license +
        " [" +
        r.ids.map((i) => i + 1).join(", ") +
        "]\n" +
        r.source,
    ),
    "",
    ...texts.map((t, i) => "\n=== " + (i + 1) + " ===\n" + t),
  ];
  writeFileSync(join(dir, "THIRD-PARTY-NOTICES.txt"), lines.join("\n") + "\n");
  writeFileSync(join(dir, "notices.json"), JSON.stringify({ rows, texts }));
}
