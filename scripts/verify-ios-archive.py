#!/usr/bin/env python3
"""Check a Hall Pass device archive against the checkout used to build it."""
import argparse
from pathlib import Path
import plistlib
import re
import subprocess
import sys

sys.dont_write_bytecode = True
import marketplace

ROOT = Path(__file__).resolve().parents[1]


def require(condition, message):
    if not condition:
        raise ValueError(message)


def plist(path):
    return plistlib.loads(path.read_bytes())


def xcrun(tool, *args):
    result = subprocess.run(["xcrun", tool, *args], capture_output=True, text=True)
    require(result.returncode == 0, f"{tool} failed")
    return result.stdout


def uuid(path):
    ids = re.findall(r"^UUID: ([\da-fA-F-]+) \(([^)]+)\)", xcrun("dwarfdump", "--uuid", path), re.M)
    require(len(ids) == 1 and ids[0][1] == "arm64", f"Expected one arm64 UUID for {path.name}")
    return ids[0][0]


def check_assets(app, binary):
    modules = marketplace.packages(checkout=app / "marketplace")
    packages = app / "marketplace/packages"
    require({p.name for p in packages.iterdir()} == {m["id"] + ".json" for m in modules},
            "Unexpected Marketplace package inventory")

    expected = {name: ROOT / name for name in ("LICENSE", "THIRD_PARTY.md")}
    expected["Notices/GPUI-iOS.txt"] = ROOT / "Vendor/gpui_platform_ios/LICENSE-APACHE"
    for directory in ("ios/Notices", "Vendor/MathJax", "Vendor/TypeScript"):
        base = ROOT / directory
        require(base.is_dir(), f"Missing source directory {directory}")
        for path in base.rglob("*"):
            if path.is_file() and not path.name.startswith("."):
                expected[str(path.relative_to(ROOT)).removeprefix("ios/")] = path
    for name in ("pyodide.js", "pyodide.asm.js", "pyodide.asm.wasm", "python_stdlib.zip", "pyodide-lock.json"):
        expected[f"Python/{name}"] = ROOT / "website/node_modules/pyodide" / name
    fonts = [ROOT / "ios/Fonts/NotoSans-Regular.ttf"]
    for family in ("Geist", "GeistMono", "Alegreya"):
        base = ROOT / "Vendor" / family
        expected[f"Vendor/{family}/OFL.txt"] = base / "OFL.txt"
        fonts.extend(base.glob("*.ttf"))
    for font in fonts:
        require(font.stat().st_size and font.read_bytes() in binary, f"Missing embedded {font.name}")
    for name, source in expected.items():
        target = app / name
        require(target.is_file() and target.stat().st_size and target.read_bytes() == source.read_bytes(),
                f"Missing or different {name}")
    return len(modules)


def verify(args):
    archive = args.archive
    app = archive / "Products/Applications/HallPass.app"
    props = plist(archive / "Info.plist")["ApplicationProperties"]
    info = plist(app / "Info.plist")
    config = dict(re.findall(r"^(\w+) *= *([^\n]+)", (ROOT / "ios/HallPass.xcconfig").read_text(), re.M))
    expected = {
        "CFBundleShortVersionString": args.version or config["MARKETING_VERSION"],
        "CFBundleVersion": args.build or config["CURRENT_PROJECT_VERSION"],
        "CFBundleIdentifier": args.bundle_id or config["PRODUCT_BUNDLE_IDENTIFIER"],
    }
    for key, value in expected.items():
        require(info[key] == props[key] == value, f"Unexpected {key}")
    require(props["ApplicationPath"] == "Applications/HallPass.app" and props["Architectures"] == ["arm64"]
            and info["CFBundleExecutable"] == "HallPass" and info["CFBundleSupportedPlatforms"] == ["iPhoneOS"]
            and set(info["UIDeviceFamily"]) == {1, 2}, "Expected Hall Pass for arm64 iPhone and iPad")
    require(plist(app / "PrivacyInfo.xcprivacy") == plist(ROOT / "ios/PrivacyInfo.xcprivacy"),
            "Privacy manifest differs from source")
    for name in ("Assets.car", "Cargo-notices.txt", "_CodeSignature/CodeResources", "embedded.mobileprovision"):
        path = app / name
        require(path.is_file() and path.stat().st_size, f"Missing or empty {name}")
    for path in app.rglob("*"):
        require(not path.is_symlink() and path.suffix not in {".xctest", ".dylib", ".dSYM", ".a"},
                "Unexpected link, test bundle, library or debug symbols in app")

    exe = app / "HallPass"
    symbols = archive / "dSYMs/HallPass.app.dSYM/Contents/Resources/DWARF/HallPass"
    require(uuid(exe) == uuid(symbols), "Executable and dSYM UUIDs differ")
    build = xcrun("vtool", "-show-build", exe)
    minimum = config["IPHONEOS_DEPLOYMENT_TARGET"]
    require(info["MinimumOSVersion"] == minimum and re.findall(r"\bplatform (\w+)", build) == ["IOS"]
            and re.findall(r"\bminos ([\d.]+)", build) == [minimum], "Wrong platform or deployment target")
    require("XCTest" not in xcrun("otool", "-L", exe), "Unexpected XCTest linkage")
    binary = exe.read_bytes()
    # Cloud policy also reads HALL_PASS_ENGINE_SMOKE in Release. Only the
    # simulator harness writes the report and runs the optional TLS probe.
    for marker in (b"hall-pass-engine-smoke.txt", b"HALL_PASS_TEST_PUBLIC_TLS"):
        require(marker not in binary, "Simulator smoke code detected")
    count = check_assets(app, binary)
    print(f"Verified Hall Pass {info['CFBundleShortVersionString']} ({info['CFBundleVersion']}), "
          f"arm64 iOS {minimum}+, matching dSYM, privacy manifest, {count} packages and local assets")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("archive", type=Path)
    for option in ("version", "build", "bundle-id"):
        parser.add_argument("--" + option, help="Expected value if overriding HallPass.xcconfig")
    try:
        verify(parser.parse_args())
    except (OSError, ValueError, KeyError, TypeError, plistlib.InvalidFileException) as error:
        reason = error.strerror if isinstance(error, OSError) else str(error)
        sys.exit(f"Archive verification failed: {reason or type(error).__name__}")
