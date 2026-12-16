"""Sign or verify the Hall Pass bundle, including the embedded Python runtime."""
import argparse
import re
import subprocess
from pathlib import Path


def identity(team):
    listing = subprocess.check_output(
        ["/usr/bin/security", "find-identity", "-v", "-p", "codesigning"], text=True
    )
    matches = set(re.findall(
        rf'([0-9A-Fa-f]{{40}}) "Developer ID Application: [^"]+ \({team}\)"', listing
    ))
    if len(matches) != 1:
        raise SystemExit(f"Expected one valid Developer ID Application identity for {team}, found {len(matches)}")
    return matches.pop()


def nested_code(app):
    # Python extensions and libraries live in Resources, outside the usual
    # nested-code locations checked by codesign --deep. Skip symlink aliases.
    main = app / "Contents/MacOS/Hall Pass"
    magic = {bytes.fromhex(h) for h in ("feedface", "feedfacf", "cafebabe", "cafebabf")}
    magic |= {m[::-1] for m in magic}
    framework = app / "Contents/Frameworks/Sparkle.framework"
    for path in sorted((app / "Contents").rglob("*")):
        if framework in path.parents:
            continue
        if path == main or path.is_symlink() or not path.is_file():
            continue
        with path.open("rb") as f:
            if f.read(4) in magic and "Mach-O" in subprocess.check_output(
                ["/usr/bin/file", "-b", path], text=True
            ):
                yield path

    # Sign the full helper bundles, then their enclosing framework. Signing
    # only their Mach-O executables breaks the resource seals.
    version = framework / "Versions/B"
    yield version / "Autoupdate"
    yield version / "XPCServices/Downloader.xpc"
    yield version / "XPCServices/Installer.xpc"
    yield version / "Updater.app"
    yield framework


def verify(path, team, *, bundle=False):
    requirement = (
        '=anchor apple generic and certificate leaf[field.1.2.840.113635.100.6.1.13] exists'
        f' and certificate leaf[subject.OU] = "{team}"'
    )
    if bundle:
        requirement += ' and identifier "org.hallpass.desktop"'
    flags = ["--deep"] if bundle else []
    subprocess.run(["/usr/bin/codesign", "--verify", "--strict", *flags, "-R", requirement, path], check=True)
    details = subprocess.check_output(
        ["/usr/bin/codesign", "-dvvv", path], stderr=subprocess.STDOUT, text=True
    )
    if not re.search(r"^Timestamp=.+", details, re.M) or not re.search(r"flags=0x[\da-f]+\([^)]*\bruntime\b", details):
        raise SystemExit(f"Missing secure timestamp or hardened runtime on {path}")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("action", choices=["sign", "verify"])
    parser.add_argument("team")
    parser.add_argument("app", type=Path)
    args = parser.parse_args()
    if not re.fullmatch("[A-Z0-9]{10}", args.team):
        parser.error("Expected a 10-character team ID")
    app = args.app.resolve(strict=True)
    if not (app / "Contents/MacOS/Hall Pass").is_file():
        parser.error("Expected a Hall Pass app bundle")
    code = list(nested_code(app))
    if app / "Contents/Resources/python/bin/python3.15" not in code:
        raise SystemExit("Missing native Python runner")
    if args.action == "sign":
        signer = identity(args.team)
        print(f"Signing {len(code)} nested binaries and Hall Pass for {args.team}", flush=True)
        cmd = ["/usr/bin/codesign", "--force", "--sign", signer, "--options", "runtime", "--timestamp"]
        subprocess.run([*cmd, *code], check=True)
        entitlements = Path(__file__).with_name("HallPass.entitlements")
        subprocess.run([*cmd, "--entitlements", entitlements, app], check=True)
    verify(app, args.team, bundle=True)
    for path in code:
        verify(path, args.team)
    print(f"Verified Developer ID, team {args.team}, hardened runtime and timestamps on Hall Pass and {len(code)} nested binaries")


if __name__ == "__main__":
    try:
        main()
    except subprocess.CalledProcessError as error:
        raise SystemExit(f"{error.cmd[0]} failed on {error.cmd[-1]}") from None
