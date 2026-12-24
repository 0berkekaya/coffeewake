// Stage console binaries for the desktop target before Tauri compiles the GUI.
import { execFileSync } from "node:child_process";
import { mkdirSync, copyFileSync, renameSync, rmSync } from "node:fs";
import { join, basename } from "node:path";
const target =
  process.env.TAURI_ENV_TARGET_TRIPLE ||
  execFileSync("rustc", ["-vV"], { encoding: "utf8" })
    .match(/^host: (.+)$/m)[1]
    .trim();
const dir = join("src-tauri", "cli-dist", target);
mkdirSync(dir, { recursive: true });
const output = execFileSync(
  "cargo",
  [
    "build",
    "--locked",
    "--release",
    "--target",
    target,
    "-p",
    "coffeewake",
    "--bins",
    "--message-format=json-render-diagnostics",
  ],
  {
    encoding: "utf8",
    maxBuffer: 32 * 1024 * 1024,
    stdio: ["ignore", "pipe", "inherit"],
  },
);
const files = new Set(["coffeewake", "cw"]);
for (const line of output.trim().split("\n")) {
  const result = JSON.parse(line);
  if (result.executable && files.delete(result.target.name)) {
    // Swap in a new inode so macOS can keep using the previous signed executable.
    const dest = join(dir, basename(result.executable));
    const stage = dest + "." + process.pid + ".tmp";
    try {
      copyFileSync(result.executable, stage);
      renameSync(stage, dest);
    } finally {
      rmSync(stage, { force: true });
    }
  }
}
if (files.size) throw new Error("Missing CLI binaries");
import { notices } from "./notices.mjs";
notices(target, dir);
