"""Builds the portable FlightSync zip.

Run from the repository root after a release build:
    python scripts/package.py --exe target/release/FlightSync.exe
"""
import argparse
import json
import pathlib
import re
import subprocess
import sys
import zipfile

ROOT = pathlib.Path(__file__).resolve().parent.parent
TOP = "FlightSync/"
COMMUNITY = ROOT / "scripts" / "build-include" / "community"


def version():
    manifest = (ROOT / "src" / "yourcontrols" / "Cargo.toml").read_text(encoding="utf-8")
    return re.search(r'^version = "([^"]+)"', manifest, re.M).group(1)


def community_files():
    """The simulator checks file sizes against layout.json, so restore Windows line endings
    where the checkout changed them."""
    package = COMMUNITY / "YourControls"
    sizes = {
        entry["path"]: entry["size"]
        for entry in json.loads((package / "layout.json").read_text(encoding="utf-8"))["content"]
    }
    for path in sorted(x for x in COMMUNITY.rglob("*") if x.is_file()):
        data = path.read_bytes()
        key = path.relative_to(package).as_posix()
        if key in sizes and len(data) != sizes[key]:
            windows = data.replace(b"\r\n", b"\n").replace(b"\n", b"\r\n")
            if len(windows) != sizes[key]:
                sys.exit(f"{key} is {len(data)} bytes but layout.json expects {sizes[key]}")
            data = windows
        yield "community/" + path.relative_to(COMMUNITY).as_posix(), data


def third_party_notices():
    """Names, licences and licence texts of the Rust crates used by the program."""
    metadata = json.loads(subprocess.check_output(
        ["cargo", "metadata", "--format-version", "1", "--locked",
         "--filter-platform", "x86_64-pc-windows-gnu"], cwd=ROOT))
    nodes = {node["id"]: node for node in metadata["resolve"]["nodes"]}
    packages = {package["id"]: package for package in metadata["packages"]}
    pending = [i for i, p in packages.items() if p["name"] == "yourcontrols"]
    used = set()
    while pending:
        current = pending.pop()
        if current in used:
            continue
        used.add(current)
        pending.extend(
            dep["pkg"] for dep in nodes[current]["deps"]
            if any(kind["kind"] != "dev" for kind in dep["dep_kinds"]))

    parts = ["Third-party Rust crates used to build FlightSync\n"]
    for package in sorted((packages[i] for i in used), key=lambda p: p["name"]):
        if package["name"].startswith("yourcontrols"):
            continue
        licence = package.get("license") or "see licence file"
        parts.append(f"\n{'=' * 70}\n{package['name']} {package['version']} - {licence}\n")
        folder = pathlib.Path(package["manifest_path"]).parent
        for file in sorted(folder.iterdir()):
            if file.is_file() and file.name.upper().startswith(("LICENSE", "LICENCE", "COPYING", "NOTICE")):
                parts.append(f"\n--- {file.name} ---\n{file.read_text(encoding='utf-8', errors='replace')}")
    return "".join(parts)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--exe", default="target/release/FlightSync.exe")
    parser.add_argument("--out", default="dist")
    args = parser.parse_args()

    exe = pathlib.Path(args.exe)
    if not exe.is_file():
        sys.exit(f"{exe} does not exist. Build it first.")

    out = pathlib.Path(args.out)
    out.mkdir(parents=True, exist_ok=True)
    target = out / f"FlightSync-v{version()}-windows-x64.zip"

    with zipfile.ZipFile(target, "w", zipfile.ZIP_DEFLATED) as archive:
        archive.write(exe, TOP + "FlightSync.exe")
        archive.write(ROOT / "SimConnect.dll", TOP + "SimConnect.dll")
        for path in sorted((ROOT / "definitions").rglob("*")):
            if path.is_file():
                archive.write(path, TOP + path.relative_to(ROOT).as_posix())
        for name, data in community_files():
            archive.writestr(TOP + name, data)
        archive.write(ROOT / "LICENSE", TOP + "licenses/LICENSE.txt")
        archive.writestr(TOP + "licenses/THIRD_PARTY_NOTICES.txt", third_party_notices())
        readme = (ROOT / "scripts" / "release-readme.txt").read_text(encoding="utf-8")
        archive.writestr(TOP + "README.txt",
                         readme.replace("{version}", version()).replace("\n", "\r\n"))

    print(target, target.stat().st_size)


if __name__ == "__main__":
    main()
