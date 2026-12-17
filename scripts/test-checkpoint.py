"""Exercise the real hook in an isolated throwaway repository."""
import json
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path


with tempfile.TemporaryDirectory() as directory:
    root = Path(directory)
    def git(*args):
        return subprocess.check_output(["git", *args], cwd=root).decode().strip()

    def hook(name):
        subprocess.run([sys.executable, "scripts/checkpoint.py"], cwd=root, check=True,
                       input=json.dumps(dict(session_id="demo",hook_event_name=name)).encode())

    git("init", "-q")
    git("config", "user.email", "test@hallpasslabs.test")
    git("config", "user.name", "Test")
    git("config", "commit.gpgsign", "false")
    git("config", "core.hooksPath", "/dev/null")
    (root / "scripts").mkdir()
    shutil.copy(Path(__file__).with_name("checkpoint.py"), root / "scripts")
    for path in ("manual.rs", "feature.rs", "removed.md"):
        (root / path).write_text("Original\n")
    git("add", ".")
    git("commit", "-qm", "Start")
    (root / "manual.rs").write_text("User edit\n")
    hook("PreToolUse")
    (root / "feature.rs").write_text("Update\n")
    (root / "new.md").write_text("Guide\n")
    (root / "removed.md").unlink()
    (root / "private-key.rs").write_text("token = 'example-not-for-commit'\n")
    hook("PostToolUse")
    hook("Stop")
    assert git("show", "--format=", "--name-only") == "feature.rs\nnew.md\nremoved.md"
    assert git("rev-list", "--count", "HEAD") == "2"
    for i in range(4):
        hook("PreToolUse")
        (root / "feature.rs").write_text(f"Step {i}\n")
        hook("PostToolUse")
    assert git("rev-list", "--count", "HEAD") == "3"
    hook("PreToolUse")
    (root / "feature.rs").write_text("Tool edit\n")
    hook("PostToolUse")
    (root / "feature.rs").write_text("User edit\n")
    hook("Stop")
    git("add", "manual.rs")
    hook("PreToolUse")
    (root / "untouched.rs").write_text("Skipped with a staged index\n")
    hook("PostToolUse")
    hook("Stop")
    assert git("rev-list", "--count", "HEAD") == "3"
    assert git("diff","--cached","--name-only") == "manual.rs"
    assert git("show", "HEAD:feature.rs") == "Step 3"
    print("Checkpoint cadence, scoped edits, sensitive files and index preservation passed")
