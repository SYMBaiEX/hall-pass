"""Collect source and license references from the exact target's Cargo metadata."""
import json
from pathlib import Path
import sys

packages = sorted(json.load(sys.stdin)["packages"], key=lambda p: (p["name"],p["version"]))
for package in packages:
    if not package["source"]:
        continue
    base = Path(package["manifest_path"]).parent
    name, version = package["name"], package["version"]
    print(f"\n{'=' * 72}\n{name} {version} · {package['license']}")
    print(f"https://crates.io/crates/{name}/{version}")
    if package["repository"]:
        print(package["repository"])
    for path in sorted(base.iterdir()):
        if path.name.lower().startswith(("license", "notice", "copying", "copyright")) and path.is_file():
            print("\n" + path.name)
            print(path.read_text(errors="replace"))
    if name == "rquickjs-sys":
        print("\nQuickJS · quickjs/LICENSE")
        print((base / "quickjs" / "LICENSE").read_text())
