"""Package the native x64 GPUI release and exercise the extracted portable ZIP."""
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import struct
import subprocess
import sys
import tempfile
import zipfile

ROOT = Path(__file__).resolve().parents[1]
TARGET = "x86_64-pc-windows-msvc"
APP = "Hall Pass"
EXE = APP + ".exe"


def check_executable(path):
    with path.open("rb") as file:
        if file.read(2) != b"MZ":
            raise ValueError("Expected a Windows executable")
        file.seek(0x3C)
        file.seek(int.from_bytes(file.read(4), "little"))
        header = file.read(96)
    if len(header) != 96 or header[:4] != b"PE\0\0" or struct.unpack_from("<H", header, 4)[0] != 0x8664:
        raise ValueError("Expected an AMD64 PE image")
    if struct.unpack_from("<H", header, 24)[0] != 0x20B or struct.unpack_from("<H", header, 92)[0] != 2:
        raise ValueError("Expected the 64-bit Windows GUI build")


def copy_runtime(executable):
    # Only ship release CRT imports from the matching Visual Studio redistributable.
    # System DLLs (including Direct3D) stay on the learner's Windows installation.
    system = Path(os.environ["SystemRoot"]) / "System32"
    pending = [executable]
    while pending:
        binary = pending.pop()
        output = subprocess.check_output(["dumpbin", "/nologo", "/dependents", binary])
        names = re.findall(rb"(?im)^\s*([\w.-]+\.dll)\s*$", output)
        if not names:
            raise RuntimeError(f"Could not identify imports in {binary.name}")
        for raw in names:
            name = raw.decode("ascii").lower()
            dest = binary.parent / name
            if dest.is_file() or name.startswith(("api-ms-", "ext-ms-")):
                continue
            if re.match(r"(vcruntime|msvcp|concrt|vcomp)14\d", name):
                redist = Path(os.environ["VCToolsRedistDir"]) / "x64"
                matches = list(redist.glob("Microsoft.VC*.CRT/" + name))
                if len(matches) != 1:
                    raise RuntimeError(f"Expected one x64 redistributable for {name} in {redist}")
                shutil.copyfile(matches[0], dest)
                pending.append(dest)
            elif not (system / name).is_file():
                raise RuntimeError(f"Unpackaged DLL required by {binary.name}: {name}")


def resources(app, metadata):
    for name in ("LICENSE", "THIRD_PARTY.md", "marketplace/LICENSE", "marketplace/catalog.json",
                 "templates/starter.json", "Art/AppIcon.png", "Art/AppIcon.svg", "Art/Prompts.md"):
        (app / name).parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(ROOT / name, app / name)
    packages = app / "marketplace/packages"
    packages.mkdir()
    for entry in json.loads((app / "marketplace/catalog.json").read_bytes())["entries"]:
        name = entry["id"] + ".json"
        shutil.copyfile(ROOT / "marketplace/packages" / name, packages / name)
    for name in ("TypeScript", "MathJax", "Geist", "GeistMono", "Alegreya"):
        shutil.copytree(ROOT / "Vendor" / name, app / "Vendor" / name,
                        ignore=shutil.ignore_patterns(".DS_Store"))
    with (app / "Cargo-notices.txt").open("wb") as notices:
        subprocess.run([sys.executable, "-B", "-X", "utf8", "scripts/notices.py"],
                       input=metadata, stdout=notices, check=True)
    shutil.copyfile(ROOT / "windows/README.txt", app / "README.txt")


def verify(archive, scratch):
    unpacked = scratch / "extracted"
    with zipfile.ZipFile(archive) as package:
        package.extractall(unpacked)
    app = unpacked / APP
    check_executable(app / EXE)
    env = {k: v for k, v in os.environ.items() if not k.upper().startswith(("HALL_PASS_", "HP_"))}
    env.update(HALL_PASS_HOME=str(scratch / "temporary profile"),
               HALL_PASS_OFFLINE="1", HALL_PASS_MARKETPLACE_DIR=str(app / "marketplace"),
               PATH=str(Path(os.environ["SystemRoot"]) / "System32"))
    for args in (["audit", app / "marketplace/packages"],
                 ["check-registry", app / "marketplace/catalog.json"],
                 ["validate", app / "templates/starter.json"]):
        subprocess.run([app / EXE, *args], env=env, cwd=unpacked, check=True, timeout=120)


def main():
    if sys.platform != "win32":
        raise SystemExit("Package on Windows in a Visual Studio x64 developer shell.")
    os.chdir(ROOT)
    subprocess.run([sys.executable, "-B", "scripts/marketplace.py", "verify"], check=True)
    metadata = subprocess.check_output(["cargo", "metadata", "--locked", "--offline",
                                        "--format-version", "1", "--filter-platform", TARGET])
    project = json.loads(metadata)
    version = next(p["version"] for p in project["packages"] if p["id"] == project["resolve"]["root"])
    binary = Path(project["target_directory"]) / "release/hall-pass.exe"
    check_executable(binary)
    output = ROOT / "dist"
    output.mkdir(exist_ok=True)
    filename = f"Hall-Pass-{version}-windows-x86_64.zip"
    with tempfile.TemporaryDirectory(dir=output) as tmp:
        scratch = Path(tmp)
        app = scratch / APP
        app.mkdir()
        shutil.copyfile(binary, app / EXE)
        copy_runtime(app / EXE)
        resources(app, metadata)
        subprocess.run([sys.executable, "-B", "scripts/install-desktop-python.py",
                        "--target", "windows-x64", "--dest", app / "python"], check=True)
        copy_runtime(app / "python/wasmtime.exe")
        archive = scratch / filename
        with zipfile.ZipFile(archive, "w", zipfile.ZIP_DEFLATED) as package:
            for file in sorted(app.rglob("*")):
                if file.is_file():
                    package.write(file, file.relative_to(scratch))
        verify(archive, scratch)
        with archive.open("rb") as file:
            digest = hashlib.file_digest(file, "sha256").hexdigest()
        archive.replace(output / filename)
        (output / (filename + ".sha256")).write_bytes(f"{digest}  {filename}\n".encode("ascii"))
    print(f"Verified unsigned Windows x64 ZIP: {output / filename}")


if __name__ == "__main__":
    main()
