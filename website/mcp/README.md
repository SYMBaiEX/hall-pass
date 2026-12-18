# Hall Pass MCP server

Use the [hosted connection](https://hallpasslabs.com/connect-mcp) at `https://hallpasslabs.com/mcp` or run the same tools offline over stdio. Neither mode requires a Hall Pass account. The tools have no access to learner profiles, progress, grading or answer keys.

## Run locally

From the repository root, with Node.js 22 or later, npm and Python 3 installed, run the following once. The dependency install needs internet access.

```sh
cd website
npm ci
python3 -B generate.py
python3 -B mcp/build.py
node --test mcp/stdio.test.js
```

The build selects public previews from the verified Marketplace build in `.study/data/`. Rebuild after updating the curriculum. The generated `catalog.js` stays local.

Configure a stdio client to start Node with the absolute path to `stdio.js`. For example, from the same `website` directory, register the server in Codex.

```sh
codex mcp add hall-pass -- node "$PWD/mcp/stdio.js"
```

## Try it

Ask “Use Hall Pass to try 24 circles at 14 degrees. Give me a hint and a link to the drawing.” You can experiment in the [free Python lesson](https://hallpasslabs.com/sample-lesson?circles=24&angle=14#demo) when you’re online.

| Tool | Example arguments | What you get |
| --- | --- | --- |
| `list_paths` | `{}` | Subjects, lesson counts and the first lesson ID in each path |
| `search_lessons` | `{"query":"Python loops","path":"web"}` | Ranked lesson IDs and titles. Only `query` is required. Use `limit` (1–10) and `offset` to page through matches. |
| `get_lesson` | `{"id":"ge09-meter-voice"}` | Opening paragraph, practice task, any starter or choices, and links to the path and Cloud lesson |
| `try_flower` | `{"circles":24,"angle":14}` | Turn total, feedback, Python loop and a link with your settings. Accepts 4–72 circles and 1–90 degrees in whole numbers. |

Some exercises use materials in the free Mac app or Hall Pass Cloud. Opening the full Cloud lesson requires sign-in. The flower tool models the loop with arithmetic and never executes learner code.
