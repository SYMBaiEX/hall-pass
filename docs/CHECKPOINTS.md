# Local checkpoints

Review the Hall Pass project hooks under **Settings → Hooks** in Codex or use
`/hooks` in the CLI. Trust the definitions after reviewing the script. This is a
per-installation setting. The hooks only run in a trusted project.

Each observed shell or patch call gets a before and after check. Four calls that
change eligible files trigger a local commit. Stop flushes smaller batches.
The subject lists affected files, and the body records actions and line totals.
No model call, prompt, transcript, remote or push is involved.

The hook skips pre-existing edits, changed files outside the observed calls,
a staged index, detached HEAD, in-progress Git operations, more than 24 files,
binary files, files over 512 KiB, hidden paths and potentially sensitive content.
Only selected source and documentation extensions qualify. Review skipped work
with `git status`. Source filters are a precaution, not a guarantee. Concurrent
edits made during a tool call can be attributed to that call. Pause automation
while multiple people or agents edit the same files.

- Pause with `touch "$(git rev-parse --git-path pause-checkpoints)"`.
- Resume with `rm "$(git rev-parse --git-path pause-checkpoints)"`.
- Inspect with `git log --grep='Hall-Pass-Checkpoint: automatic' --stat`.
- Undo a selected checkpoint on a clean working tree with `git revert <hash>`.
- Run `python3 scripts/test-checkpoint.py` to test with a throwaway repository.

For migrations or changes spanning multiple packages, use explicit named commits
at each logical boundary. Commit generated assets and manifests deliberately.
