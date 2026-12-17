"""Quiet, repository-local Codex hook. No prompts, transcripts, models or network."""
import fcntl
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys

SOURCE = {".rs", ".js", ".cjs", ".mjs", ".ts", ".css", ".html", ".py", ".sh",
          ".swift", ".md", ".toml", ".wgsl", ".metal", ".glsl", ".frag", ".sql"}
PRIVATE = re.compile(r"(^|/)(\.|private/|vendor/|target/|node_modules/)|secret|credential|password|token|keychain", re.I)
SENSITIVE = re.compile(rb"-----BEGIN [A-Z ]*PRIVATE KEY|(?:gh[pousr]_|github_pat_|sk-|AKIA)[A-Za-z0-9_-]{12,}|(?:password|secret|token|api[_-]?key)\s*[:=]\s*['\"][^'\"]{12,}", re.I)


def git(*args):
    return subprocess.check_output(["git", "--literal-pathspecs", *args], stderr=subprocess.DEVNULL)


def changes():
    entries = git("status", "-z", "--porcelain=v1", "--no-renames", "-uall").split(b"\0")
    if any(row and row[:2] not in (b"??", b" M", b" D") for row in entries):
        return None  # A user owns the index, or a merge is unresolved.
    return {os.fsdecode(row[3:]): row[:2].decode() for row in entries if row}


def signature(name, status):
    file = Path(name)
    if (file.suffix not in SOURCE or PRIVATE.search(name) or not re.fullmatch(r"[\w./-]+", name)
            or file.is_symlink() or file.is_absolute() or file.resolve() != Path.cwd() / file):
        return None
    if status == " D":
        return "removed"
    if not file.is_file() or file.stat().st_size > 512 * 1024:
        return None
    data = file.read_bytes()
    if b"\0" in data or SENSITIVE.search(data):
        return None
    return hashlib.sha256(data).hexdigest() + str(file.stat().st_mode)


def checkpoint(pending, dirty):
    paths = sorted(pending)
    if not paths or len(paths) > 24:
        return
    # Never stage unrelated changes. Intent-to-add lets --only include new files.
    new = [p for p in paths if dirty[p] == "??"]
    if new:
        git("add", "-N", "--", *new)
    try:
        labels = {"??": "Add", " M": "Update", " D": "Remove"}
        names = ", ".join(Path(p).name for p in paths[:3])
        title = f"{labels[dirty[paths[0]]] if len(paths)==1 else 'Update'} {names}"
        if len(paths) > 3:
            title += f" and {len(paths)-3} more"
        body = "\n".join(f"{labels[dirty[p]]} {p}" for p in paths)
        stats = git("diff", "--shortstat", "HEAD", "--", *paths).decode().strip()
        git("commit", "--only", "-m", title[:72], "-m", body + "\n\n" + stats,
            "-m", "Hall-Pass-Checkpoint: automatic", "--", *paths)
    except subprocess.CalledProcessError:
        if new:
            git("restore", "--staged", "--", *new)
        raise


def run(event, state_file, metadata):
    if any((metadata / x).exists() for x in (
            "MERGE_HEAD", "REVERT_HEAD", "CHERRY_PICK_HEAD", "rebase-merge", "rebase-apply",
            "sequencer", "BISECT_LOG", "index.lock", "pause-checkpoints")):
        return
    head = git("symbolic-ref", "--quiet", "HEAD").decode().strip() + git("rev-parse","HEAD").decode().strip()
    dirty = changes()
    state = json.loads(state_file.read_text()) if state_file.exists() else {}
    if dirty is None or state.get("head") != head:
        state = {"head": head, "pending": {}, "edits": 0}
    if dirty is None:
        state_file.write_text(json.dumps(state))
        return
    kind = event["hook_event_name"]
    pending = state["pending"]
    if kind == "PreToolUse":
        # Files dirty before this call belong to the user unless this hook saw
        # their last edit. Forget paths changed since our previous tool.
        state["before"] = list(dirty)
        state["tool"] = event.get("tool_use_id")
    elif kind == "PostToolUse":
        before = state.pop("before", None)
        if before is None or state.pop("tool", None) != event.get("tool_use_id"):
            return
        changed = False
        for path in set(dirty).difference(before).union(pending):
            value = signature(path, dirty[path]) if path in dirty else None
            if value and pending.get(path) != value:
                pending[path] = value
                changed = True
        state["edits"] += int(changed)
    for path, digest in list(pending.items()):
        if path not in dirty or signature(path, dirty[path]) != digest:
            del pending[path]
    if kind == "Stop" or (kind == "PostToolUse" and state["edits"] >= 4):
        checkpoint(pending, dirty)
        state_file.unlink(missing_ok=True)
    else:
        state_file.write_text(json.dumps(state))


def main():
    os.chdir(git("rev-parse", "--show-toplevel").decode().strip())
    if Path(__file__).resolve() != Path.cwd() / "scripts/checkpoint.py":
        return
    event = json.load(sys.stdin)
    metadata = Path(git("rev-parse","--absolute-git-dir").decode().strip())
    key = hashlib.sha256(event["session_id"].encode()).hexdigest()[:24]
    with (metadata / "checkpoint.lock").open("a") as lock:
        fcntl.flock(lock, fcntl.LOCK_EX)
        run(event, metadata / ("checkpoint-" + key + ".json"), metadata)


if __name__ == "__main__":
    try:
        main()
    except (OSError, ValueError, KeyError, subprocess.CalledProcessError):
        # Leave the working files in place and never interrupt the user's turn.
        pass
