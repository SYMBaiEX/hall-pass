"""Stage verified WASI Python and the Wasmtime CLI into a fresh package directory."""

import argparse
import hashlib
import io
from pathlib import Path
import shutil
import tarfile
import tempfile
import urllib.request
import zipfile


# VMware published the digest alongside the self-contained module at WASM + ".sha256sum".
WASM = (
    "https://github.com/vmware-archive/webassembly-language-runtimes/releases/download/"
    "python/3.12.0%2B20231211-040d5a6/python-3.12.0.wasm"
)
WASM_SHA256 = "e5dc5a398b07b54ea8fdb503bf68fb583d533f10ec3f930963e02b9505f7a763"

# Asset digests from https://api.github.com/repos/bytecodealliance/wasmtime/releases/tags/v48.0.12
VERSION = "v48.0.12"
CLI = {
    "linux-x64": (
        "linux.tar.xz", 11536704,
        "192000198d9ea5b543d4a4d8623fe222ac6648ee75537cb040a0677334d128d3",
    ),
    "windows-x64": (
        "windows.zip", 13055334,
        "65b62b3bddd56d13089a3f89e89beab526acf91e50edb6e3b5e54b21115161cb",
    ),
}


def verified(url, size, digest):
    with urllib.request.urlopen(url, timeout=90) as response:
        data = response.read(size + 1)
    if len(data) != size or hashlib.sha256(data).hexdigest() != digest:
        raise ValueError(f"Runtime size or SHA-256 mismatch for {url}")
    return data


def install(target, dest):
    suffix, size, digest = CLI[target]
    asset = f"wasmtime-{VERSION}-x86_64-{suffix}"
    url = f"https://github.com/bytecodealliance/wasmtime/releases/download/{VERSION}/{asset}"
    archive = io.BytesIO(verified(url, size, digest))
    folder = f"wasmtime-{VERSION}-x86_64-{suffix.split('.')[0]}"
    # Copy just two known members. Never extract archive paths into the package.
    if target == "windows-x64":
        name = "wasmtime.exe"
        with zipfile.ZipFile(archive) as package:
            binary = package.read(f"{folder}/{name}")
            license_text = package.read(f"{folder}/LICENSE")
    else:
        name = "wasmtime"
        with tarfile.open(fileobj=archive, mode="r:xz") as package:
            binary = package.extractfile(f"{folder}/{name}").read()
            license_text = package.extractfile(f"{folder}/LICENSE").read()

    module = verified(WASM, 26267204, WASM_SHA256)
    dest.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=dest.parent) as tmp:
        stage = Path(tmp) / "python"
        notices = stage / "licenses"
        notices.mkdir(parents=True)
        for notice in ("PSF.txt", "VMware-LICENSE.txt", "VMware-NOTICE.txt"):
            shutil.copyfile(Path(__file__).with_name("desktop-python") / notice, notices / notice)
        (notices / "Wasmtime-LICENSE.txt").write_bytes(license_text)
        (notices / "Sources.txt").write_text(
            f"{url}\nSHA-256 {digest}\n\n{WASM}\nSHA-256 {WASM_SHA256}\n\n"
            "https://github.com/python/cpython/blob/v3.12.0/LICENSE\n"
            "https://github.com/vmware-archive/webassembly-language-runtimes/tree/"
            "040d5a6a4301dda3b2673a6dfa4878dde7d59a51\n", encoding="utf-8"
        )
        (stage / "python.wasm").write_bytes(module)
        (stage / name).write_bytes(binary)
        (stage / name).chmod(0o755)
        stage.rename(dest)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--target", choices=CLI, required=True)
    parser.add_argument("--dest", type=Path, required=True)
    args = parser.parse_args()
    install(args.target, args.dest)
