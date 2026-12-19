"""Exercise the actual native archive in a temporary, disconnected profile.

Run on the target OS with Python 3.11+, the pinned Marketplace checkout and a
display. On Linux use xvfb-run -a and install xdotool and Mesa Vulkan drivers.
No progress, profiles, package caches or account sessions are reused.
"""
import argparse
import ctypes
from ctypes import wintypes
import json
import os
from pathlib import Path
import subprocess
import sys
import tarfile
import tempfile
import time
import zipfile


ROOT = Path(__file__).resolve().parents[1]
FIELD = "edu.fieldnotes"


def require(condition, message):
    if not condition:
        raise RuntimeError(message)


def unpack(archive, dest, windows):
    if windows:
        with zipfile.ZipFile(archive) as package:
            package.extractall(dest)
        app = dest / "Hall Pass"
        launch = binary = app / "Hall Pass.exe"
        resources = app
    else:
        with tarfile.open(archive, "r:gz") as package:
            package.extractall(dest, filter="data")
        app = dest / "Hall-Pass"
        launch = app / "hall-pass"
        binary = app / "bin/hall-pass"
        resources = app / "Resources"
        require(os.access(launch, os.X_OK) and os.access(binary, os.X_OK),
                "Linux launcher and executable must retain execute permissions")
        require((resources / "Art/AppIcon.png").is_file(), "Missing application icon")

    require(binary.is_file() and binary.stat().st_size, f"Missing binary {binary.name}")
    require((app / "README.txt").is_file(), "Missing README.txt")
    runner = resources / "python" / ("wasmtime.exe" if windows else "wasmtime")
    require(runner.is_file() and os.access(runner, os.X_OK), "Missing executable Python host")
    require(any(p.is_file() and p.stat().st_size for p in (resources / "python/licenses").rglob("*")),
            "Missing Python runtime notices")
    for name in ("LICENSE", "THIRD_PARTY.md", "Cargo-notices.txt", "python/python.wasm",
                 "marketplace/LICENSE", "marketplace/catalog.json", "templates/starter.json"):
        file = resources / name
        require(file.is_file() and file.stat().st_size, f"Missing or empty {name}")
    for name in ("TypeScript/lib/typescript.js", "TypeScript/lib/lib.es5.d.ts",
                 "MathJax/math.js", "Geist/Geist-Regular.ttf",
                 "GeistMono/GeistMono-Regular.ttf", "Alegreya/Alegreya.ttf"):
        file = resources / "Vendor" / name
        require(file.read_bytes() == (ROOT / "Vendor" / name).read_bytes(),
                f"Packaged vendor file differs from checkout: {name}")
    for name in ("Modules", "LastGood", "progress.json", "cloud"):
        require(not (resources / name).exists(), f"Unexpected learner files: {name}")
    return launch, resources


def environment(folder):
    # Keep display and OS runtime variables. Do not inherit developer overrides.
    env = {k: v for k, v in os.environ.items()
           if not k.upper().startswith(("HALL_PASS_", "HP_", "PYTHON"))}
    folder.mkdir()
    env.update(HALL_PASS_HOME=str(folder / "Learner data"), HALL_PASS_OFFLINE="1",
               HALL_PASS_REGISTRY="", HOME=str(folder), USERPROFILE=str(folder),
               APPDATA=str(folder / "Roaming"), LOCALAPPDATA=str(folder / "Local"),
               XDG_CACHE_HOME=str(folder / "cache"), XDG_CONFIG_HOME=str(folder / "config"),
               XDG_DATA_HOME=str(folder / "data"), XDG_STATE_HOME=str(folder / "state"))
    if sys.platform == "linux":
        env.pop("WAYLAND_DISPLAY", None)
        env["PATH"] = "/usr/bin:/bin"
    elif sys.platform == "win32":
        env["PATH"] = str(Path(os.environ["SystemRoot"]) / "System32")
    return env


def cli(launch, cwd, env, *args, reject=False):
    result = subprocess.run([str(launch), *args], env=env, cwd=cwd, timeout=120,
                            stdin=subprocess.DEVNULL, capture_output=True,
                            encoding="utf-8", errors="replace")
    require(result.returncode == (1 if reject else 0),
            f"{args[0]} exited {result.returncode}\n{result.stdout}\n{result.stderr}")
    return result.stdout.strip()


def check_lessons(launch, cwd, resources):
    env = environment(cwd / "CLI home")
    modules = Path(env["HALL_PASS_HOME"]) / "Modules"
    require(not cli(launch, cwd, env, "list"), "First launch must have an empty library")
    require(not cli(launch, cwd, env, "marketplace", "list"), "Unexpected offline cache")
    cli(launch, cwd, env, "marketplace", "install", FIELD, reject=True)
    market = resources / "marketplace"
    catalog = market / "catalog.json"
    require(catalog.read_bytes() == (ROOT / "marketplace/catalog.json").read_bytes(),
            "Shipped catalog differs from the pinned checkout")
    checked = cli(launch, cwd, env, "check-registry", catalog)
    expected = {row["id"] for row in json.loads(catalog.read_bytes())["entries"]}
    require(set(checked.splitlines()) == {name + " verified" for name in expected}
            and FIELD in expected, "Incomplete catalog verification")
    cli(launch, cwd, {**env, "HALL_PASS_MARKETPLACE_DIR": str(market)},
        "marketplace", "install", FIELD)
    require((modules / (FIELD + ".json")).read_bytes() ==
            (market / "packages" / (FIELD + ".json")).read_bytes(), "Installed module mismatch")
    require(cli(launch, cwd, env, "list").startswith(FIELD + " v"), "Offline restart lost install")
    require("8 lessons" in cli(launch, cwd, env, "test-marketplace", modules),
            "Field Notes grading did not run")
    print("Offline install, restart and grading passed (Field Notes, including JS and SQL)")

    # Put each runner through one real exercise, with the shipped template
    # providing a small module independent of other lessons in the path.
    pack = json.loads((market / "packages/org.hallpass.web.json").read_bytes())
    exercises = [lesson["exercise"] for course in pack["courses"]
                 for chapter in course["chapters"] for lesson in chapter["lessons"]]
    sample = json.loads((resources / "templates/starter.json").read_bytes())
    lesson = sample["courses"][0]["chapters"][0]["lessons"][0]
    checks = cwd / "Grading checks"
    checks.mkdir()
    source = checks / "example.readings.json"
    for kind in ("ts", "py"):
        lesson["exercise"] = next(e for e in exercises if e["kind"] == kind)
        if kind == "py":
            # The host runs beside python.wasm, with no guest filesystem grants.
            lesson["exercise"]["solution"] = (
                "import os\nassert not os.getenv('HALL_PASS_HOME')\n"
                "assert not os.path.exists('python.wasm')\n" + lesson["exercise"]["solution"]
            )
        source.write_text(json.dumps(sample), encoding="utf-8")
        require("1 lessons" in cli(launch, cwd, env, "test-marketplace", checks),
                f"{kind} grading did not run")
    source.write_text("{}", encoding="utf-8")
    cli(launch, cwd, env, "install", source, reject=True)
    cli(launch, cwd, env, "marketplace", "remove", FIELD)
    require(not cli(launch, cwd, env, "list"), "Removed path still active")
    print("TypeScript and Python execution, invalid import rejection and removal passed")


def visible_window(pid):
    if sys.platform == "linux":
        result = subprocess.run(["xdotool", "search", "--onlyvisible", "--all",
                                 "--pid", str(pid), "--name", "^Hall Pass"],
                                capture_output=True, timeout=3)
        return result.returncode == 0 and bool(result.stdout.strip())

    user = ctypes.WinDLL("user32", use_last_error=True)
    found = []
    callback = ctypes.WINFUNCTYPE(wintypes.BOOL, wintypes.HWND, wintypes.LPARAM)

    @callback
    def inspect(handle, unused):
        owner = wintypes.DWORD()
        hwnd = wintypes.HWND(handle)
        user.GetWindowThreadProcessId(hwnd, ctypes.byref(owner))
        if owner.value == pid and user.IsWindowVisible(hwnd) and not user.IsHungAppWindow(hwnd):
            title = ctypes.create_unicode_buffer(256)
            user.GetWindowTextW(hwnd, title, len(title))
            if title.value.startswith("Hall Pass"):
                found.append(handle)
        return True

    require(user.EnumWindows(inspect, 0), "Could not enumerate Windows desktop")
    return bool(found)


def check_window(launch, cwd):
    env = environment(cwd / "First launch")
    modules = Path(env["HALL_PASS_HOME"]) / "Modules"
    with tempfile.TemporaryFile() as log:
        app = subprocess.Popen([str(launch)], cwd=cwd, env=env, stdin=subprocess.DEVNULL,
                               stdout=log, stderr=subprocess.STDOUT)
        try:
            deadline = time.monotonic() + 30
            while time.monotonic() < deadline and app.poll() is None:
                if visible_window(app.pid):
                    time.sleep(2)
                    if app.poll() is None and visible_window(app.pid):
                        require(modules.is_dir() and not any(modules.iterdir()),
                                "First launch did not create a clean Modules directory")
                        print("First launch created a visible Hall Pass window and empty library")
                        return
                time.sleep(0.25)
            raise RuntimeError(f"GUI did not stay visible (exit={app.poll()}). "
                               "Check the desktop session and GPU driver. Linux needs Vulkan.")
        finally:
            if app.poll() is None:
                app.terminate()
                try:
                    app.wait(timeout=5)
                except subprocess.TimeoutExpired:
                    app.kill()
                    app.wait(timeout=5)
            log.seek(0)
            print(log.read().decode("utf-8", "replace")[-4000:], file=sys.stderr)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("archive", type=Path)
    args = parser.parse_args()
    require(sys.platform in ("win32", "linux"), "Run on the native release OS")
    with tempfile.TemporaryDirectory(prefix="Hall Pass smoke ") as folder:
        cwd = Path(folder)
        launch, resources = unpack(args.archive, cwd / "unpacked", sys.platform == "win32")
        check_lessons(launch, cwd, resources)
        check_window(launch, cwd)


if __name__ == "__main__":
    main()
