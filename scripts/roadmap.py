"""Validate dependencies and generate a portable roadmap from the same task list."""
import argparse
import json
import re
from graphlib import TopologicalSorter
from pathlib import Path

DOCS = Path(__file__).resolve().parents[1] / "docs"


def schedule(tasks):
    nodes = {n["id"]: n for n in tasks}
    if not tasks or len(nodes) != len(tasks):
        raise ValueError("Expected unique tasks")
    for key, n in nodes.items():
        if not re.fullmatch("[a-z][a-z0-9-]*", key) or key in ("constructor", "prototype"):
            raise ValueError(key)
        if not all(n[field].strip() for field in ("owner", "title", "detail")):
            raise ValueError(key)
        if n["status"] not in ("tested", "pilot", "next", "decision"):
            raise ValueError(key)
        if len(set(n["deps"])) != len(n["deps"]) or set(n["deps"]) - nodes.keys():
            raise ValueError("Invalid dependency for " + key)
    graph = TopologicalSorter({k: n["deps"] for k, n in nodes.items()})
    graph.prepare()
    ordered = []
    wave = 0
    while graph.is_active():
        batch = graph.get_ready()
        wave += 1
        for key in batch:
            n = nodes[key]
            ready = all(nodes[d]["status"] in ("tested", "pilot") for d in n["deps"])
            if not ready and n["status"] in ("tested", "pilot"):
                raise ValueError("Unfinished prerequisite for " + key)
            ordered.append(dict(n, wave=wave, ready=ready))
        graph.done(*batch)
    return ordered


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    tasks = schedule(json.loads((DOCS / "roadmap.json").read_text()))
    template = (DOCS / "roadmap.template.html").read_text()
    data = json.dumps(tasks, ensure_ascii=False).replace("<", r"\u003c")
    output = template.replace("__GRAPH__", data)
    target = DOCS / "roadmap.html"
    if args.check:
        if target.read_text() != output:
            raise SystemExit("Regenerate with python3 scripts/roadmap.py")
    else:
        target.write_text(output)
    for n in tasks:
        label = n["status"] if n["ready"] else "blocked"
        print(f'{n["wave"]} · {label:9} {n["title"]}')
