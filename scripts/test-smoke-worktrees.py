"""Exercise smoke.sh offline with two tiny same-name packages and no GUI."""
import os
from pathlib import Path
import shutil
import subprocess
from tempfile import TemporaryDirectory
import time
import unittest

SCRIPTS = Path(__file__).resolve().parent
MAIN = r'''
use std::{env, fs, path::PathBuf, thread, time::Duration};

fn main() {
    let home = PathBuf::from(env::var("HALL_PASS_HOME").unwrap());
    let identity = format!("BIN/{}", hall_pass::identity());
    if home.join("first").exists() {
        fs::write(home.join("complete"), identity).unwrap();
        return;
    }
    fs::write(home.join("first"), identity).unwrap();
    // Give the second checkout time to publish its build before this restart.
    if let Ok(path) = env::var("WAIT_FOR") {
        for _ in 0..600 {
            if PathBuf::from(&path).exists() { return; }
            thread::sleep(Duration::from_millis(50));
        }
        panic!("second checkout did not finish");
    }
}
'''


def checkout(root, name, env):
    tree = root / name
    subprocess.run(["cargo", "new", "--vcs", "none", "--name", "hall-pass", name],
                   cwd=root, env=env, check=True)
    (tree / "scripts").mkdir()
    for script in ("smoke.sh", "smoke-rustc.sh"):
        shutil.copy2(SCRIPTS / script, tree / "scripts")
    (tree / "templates").mkdir()
    (tree / "templates/starter.json").write_text("{}")
    with (tree / "Cargo.toml").open("a") as manifest:
        manifest.write("\n[features]\nvisual-tests = []\n")
    (tree / "src/main.rs").write_text(MAIN.replace("BIN", name))
    (tree / "src/lib.rs").write_text(f'pub fn identity() -> &\'static str {{ "{name}" }}')
    subprocess.run(["cargo", "generate-lockfile"], cwd=tree, env=env, check=True)
    return tree


class SmokeWorktrees(unittest.TestCase):
    def test_workspace_wrapper_consumes_parent_once(self):
        wrapper = SCRIPTS / "smoke-rustc.sh"
        with TemporaryDirectory(prefix="wrapper test ") as tmp:
            root = Path(tmp)
            # Bound a regression to two Bash launches, even when exec reuses the PID.
            guard = root / "limit.bash"
            guard.write_text('[[ ${WRAPPER_DEPTH:-0} -lt 2 ]] || exit 72\n'
                             'export WRAPPER_DEPTH=$((${WRAPPER_DEPTH:-0} + 1))\n')
            alias = root / "linked wrapper"
            alias.symlink_to(wrapper)
            copy = root / "other checkout"
            shutil.copy2(wrapper, copy)
            parent = root / "real wrapper"
            parent.write_text('#!/bin/bash\nprintf "parent:"\nexec "$@"\n')
            parent.chmod(0o755)
            for path in (wrapper, alias, copy, parent):
                with self.subTest(parent=path):
                    env = dict(os.environ, HALL_PASS_PARENT_WRAPPER=str(path),
                               BASH_ENV=str(guard), WRAPPER_DEPTH="0")
                    output = subprocess.check_output(
                        [wrapper, "/usr/bin/printf", "<%s>", "two words", "", "*"],
                        env=env, text=True, timeout=3)
                    prefix = "parent:" if path == parent else ""
                    self.assertEqual(output, prefix + "<two words><><*>")

    def test_older_checkout_and_overlapping_restart(self):
        with TemporaryDirectory(prefix="smoke test ") as tmp:
            root = Path(tmp)
            env = dict(os.environ, CARGO_NET_OFFLINE="true", CARGO_TARGET_DIR=str(root / "shared"))
            for key in ("HALL_PASS_BUNDLE", "WAIT_FOR", "CARGO_BUILD_BUILD_DIR",
                        "RUSTC_WRAPPER", "RUSTC_WORKSPACE_WRAPPER", "CARGO_BUILD_RUSTC_WORKSPACE_WRAPPER"):
                env.pop(key, None)
            first = checkout(root, "first", env)
            second = checkout(root, "second", env)
            for source in (second / "src").glob("*.rs"):
                os.utime(source, (946684800, 946684800))

            gate = root / "continue"
            command = ["bash", "scripts/smoke.sh"]
            with subprocess.Popen(command, cwd=first, env=dict(env, WAIT_FOR=str(gate)),
                                  stdout=subprocess.PIPE, text=True) as app:
                try:
                    home = Path(app.stdout.readline().strip())
                    self.assertEqual(home.parent.resolve(), (first / ".build").resolve())
                    for _ in range(600):
                        marker = home / "first"
                        if app.poll() is not None or (marker.exists() and marker.read_text()):
                            break
                        time.sleep(0.05)
                    self.assertEqual((home / "first").read_text(), "first/first")
                    output = subprocess.check_output(command, cwd=second, env=env, text=True, timeout=25)
                    other = Path(output.splitlines()[0])
                    for marker in ("first", "complete"):
                        self.assertEqual((other / marker).read_text(), "second/second")
                finally:
                    gate.touch()
                self.assertEqual(app.wait(timeout=10), 0)
                self.assertEqual((home / "complete").read_text(), "first/first")


if __name__ == "__main__":
    unittest.main()
