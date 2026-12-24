"""Assemble local test artifacts from prebuilt binaries. No signing credentials or network."""
import argparse
import hashlib
import json
import os
import plistlib
import re
import shutil
import subprocess
import tempfile
import zipfile
from pathlib import Path

REPO = Path(__file__).resolve().parents[1]
DESKTOP = REPO / "apps/desktop"
NATIVE = DESKTOP / "src-tauri"
TARGET = REPO / "target"
HERE = REPO / "packaging"
VERSION = json.loads((DESKTOP / "package.json").read_text())["version"]

def run(*args):
    subprocess.run([str(a) for a in args], check=True)

def verify(ok, label):
    if not ok:
        raise RuntimeError(label)

def prepare(root, tag, triple, binary):
    dest = root / ("Coffeewake-" + tag)
    dest.mkdir()
    cli = NATIVE / "cli-dist" / triple
    exe = binary.read_bytes()
    home = str(Path.home())
    if len(home) > 3:
        verify(all((home + sep).encode() not in exe for sep in ["/", chr(92)]),
               "Local home path found. Remap build paths per docs/packaging.md.")
    notices = json.loads((cli / "notices.json").read_text())
    verify(notices["rows"] and all(row["ids"] and all(notices["texts"][i].strip()
           for i in row["ids"]) for row in notices["rows"]), "Missing notice")
    suffix = ".exe" if "windows" in triple else ""
    for name in ("cw" + suffix, "coffeewake" + suffix, "notices.json"):
        verify((cli / name).read_bytes() in exe, f"Rebuild desktop before packaging {name}")
        if name != "notices.json":
            shutil.copy2(cli / name, dest)
    shutil.copy2(cli / "THIRD-PARTY-NOTICES.txt", dest)
    shutil.copy2(REPO / "LICENSE", dest)
    shutil.copy2(REPO / "docs/cli.md", dest / "CLI.md")
    shutil.copy2(HERE / ("README-" + tag.split("-")[0] + ".txt"), dest / "README.txt")
    return dest

def windows(root, out, triple):
    build = TARGET / triple / "release"
    exe = build / "coffeewake-desktop.exe"
    dest = prepare(root, "Windows-x64", triple, exe)
    dll = build / "WebView2Loader.dll"
    loader = json.loads((REPO / "licenses/loader.json").read_text())
    verify(hashlib.sha256(dll.read_bytes()).hexdigest() == loader["sha256"], "Wrong loader")
    for f in (exe, dll):
        data = f.read_bytes()
        pe = int.from_bytes(data[60:64], "little")
        verify(data[pe:pe+6] == b"PE\0\0\x64\x86", "Expected x64")
        shutil.copy2(f, dest)
    with zipfile.ZipFile(out / "Coffeewake-Windows-x64.zip", "w", zipfile.ZIP_DEFLATED) as archive:
        for item in sorted(dest.iterdir()):
            archive.write(item, dest.name + "/" + item.name)
    setup = out / f"Coffeewake-{VERSION}-Windows-x64-Setup.exe"
    opt = "/" if os.name == "nt" else "-"
    run("makensis", opt+"V2", opt+"DVERSION="+VERSION, opt+"DPAYLOAD="+str(dest),
        opt+"DOUTPUT="+str(setup), HERE / "windows.nsi")

def mac(root, out):
    original = TARGET / "release/bundle/macos/Coffeewake.app"
    verify(plistlib.loads((original/"Contents/Info.plist").read_bytes())["CFBundleShortVersionString"] == VERSION, "Wrong bundle version")
    dest = prepare(root, "macOS", "aarch64-apple-darwin", original / "Contents/MacOS/coffeewake-desktop")
    app = dest / "Coffeewake.app"
    run("ditto", original, app)
    resources = app / "Contents/Resources"
    for name in ("LICENSE","THIRD-PARTY-NOTICES.txt","CLI.md"):
        shutil.copy2(dest / name, resources)
    run("codesign","--force","--sign","-","--timestamp=none", app)
    run("codesign","--verify","--strict","--deep",app)
    run("ditto","-c","-k","--keepParent","--norsrc",dest,out / "Coffeewake-macOS-arm64.zip")
    image = root / "disk"
    image.mkdir()
    run("ditto",app,image / app.name)
    (image / "Applications").symlink_to("/Applications")
    shutil.copy2(dest / "README.txt", image)
    dmg = out / f"Coffeewake-{VERSION}-macOS-arm64.dmg"
    run("hdiutil","create","-ov","-volname","Coffeewake","-srcfolder",image,
        "-format","UDZO","-fs","HFS+",dmg)
    run("hdiutil","verify",dmg)

if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("platform",choices=["mac","windows","both"])
    parser.add_argument("--out", type=Path,default=TARGET/"packages")
    parser.add_argument("--windows-target",choices=["x86_64-pc-windows-msvc","x86_64-pc-windows-gnullvm"],default="x86_64-pc-windows-msvc")
    args = parser.parse_args()
    verify(re.fullmatch(r"[0-9]+\.[0-9]+\.[0-9]+",VERSION),"Use a numeric package version")
    verify(json.loads((NATIVE/"tauri.conf.json").read_text())["version"]==VERSION and
           f'version = "{VERSION}"' in (REPO/"Cargo.toml").read_text(),"Version mismatch")
    dest = args.out.resolve()
    dest.mkdir(exist_ok=True,parents=True)
    with tempfile.TemporaryDirectory(dir=TARGET) as tmp:
        if args.platform in ("windows","both"):
            windows(Path(tmp),dest,args.windows_target)
        if args.platform in ("mac","both"):
            mac(Path(tmp),dest)
