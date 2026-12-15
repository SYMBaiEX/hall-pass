"""Build the local catalog, check PRs and produce pinned GitHub listings.

Requires Python 3.10+ with only the standard library. Never runs lesson code.
"""
import argparse
import base64
import hashlib
import json
import re
import subprocess
import sys
from collections import Counter
from datetime import date
from pathlib import Path
from urllib.parse import urlsplit

ROOT = Path(__file__).resolve().parent
MAX = 16 * 1024 * 1024
META = "id version title description category difficulty author license prerequisites tags minutes".split()
CODE = {"py", "js", "ts", "sql"}
SLUG = re.compile(r"[a-z0-9](?:[a-z0-9-]{0,84}[a-z0-9])?\Z")
SEMVER = re.compile(
    r"(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)"
    r"(?:-([a-zA-Z0-9-]+(?:\.[a-zA-Z0-9-]+)*))?"
    r"(?:\+[a-zA-Z0-9-]+(?:\.[a-zA-Z0-9-]+)*)?\Z", re.ASCII
)


def require(test, message):
    if not test:
        raise ValueError(message)


def version(value):
    match = SEMVER.fullmatch(value)
    require(match, f"Invalid SemVer {value!r}")
    major, minor, patch, pre = match.groups()
    require(all(int(n) < 2**64 for n in (major, minor, patch)), "Version component too large")
    parts = []
    for part in pre.split(".") if pre else []:
        if part.isdigit():
            require(part == "0" or not part.startswith("0"), f"Invalid prerelease {value}")
            parts.append((0, int(part)))
        else:
            parts.append((1, part))
    return int(major), int(minor), int(patch), not pre, parts


def unique_keys(items):
    data = {}
    for key, value in items:
        require(key not in data, f"Duplicate field {key}")
        data[key] = value
    return data


def read(path):
    require(path.is_file() and not path.is_symlink(), f"Expected a regular file at {path}")
    require(path.stat().st_size <= MAX, f"File exceeds 16 MiB at {path}")
    return path.read_bytes()


def load(data):
    return json.loads(data.decode("utf-8"), object_pairs_hook=unique_keys)


def schema(name, obj):
    """The v1 snapshots use a small, closed subset of JSON Schema."""
    root = load(read(ROOT / "schemas" / f"{name}.schema.json"))
    types = {"boolean": bool, "integer": int, "array": list, "object": dict, "string": str}

    def visit(rule, value, path):
        if "$ref" in rule:
            rule = root["$defs"][rule["$ref"].split("/")[-1]]
        kind = rule["type"]
        require(type(value) is types[kind], f"{path} requires {kind}")
        if "enum" in rule:
            require(value in rule["enum"], f"{path} must be one of {rule['enum']}")
        if "const" in rule:
            require(value == rule["const"], f"{path} must be {rule['const']}")
        if kind == "string":
            require(rule.get("minLength", 0) <= len(value) <= rule.get("maxLength", MAX),
                    f"{path} has an invalid length")
            if "pattern" in rule:
                require(re.search(rule["pattern"], value), f"{path} fails {rule['pattern']}")
            if rule.get("format") == "date":
                calendar_date(value)
        if kind == "integer":
            maximum = rule.get("maximum", 2**32 - 1)
            require(rule.get("minimum", 0) <= value <= maximum, f"{path} out of range")
        if kind == "array":
            require(rule.get("minItems", 0) <= len(value) <= rule.get("maxItems", MAX),
                    f"{path} has an invalid item count")
            for i, item in enumerate(value):
                visit(rule["items"], item, f"{path}[{i}]")
            if rule.get("uniqueItems"):
                require(len(set(value)) == len(value), f"{path} requires distinct items")
        if kind == "object":
            require(len(value) <= rule.get("maxProperties", MAX), f"{path} has too many fields")
            properties = rule.get("properties", {}).copy()
            required = set(rule.get("required", []))
            for condition in rule.get("allOf", []):
                if value.get("kind") in condition["if"]["properties"]["kind"]["enum"]:
                    required.update(condition["then"]["required"])
                    for key, extra in condition["then"]["properties"].items():
                        properties[key] = properties[key] | extra
            missing = required - value.keys()
            require(not missing, f"{path} missing {', '.join(sorted(missing))}")
            for key, item in value.items():
                field = properties.get(key, rule.get("additionalProperties"))
                require(isinstance(field, dict), f"{path}.{key} is unknown")
                visit(field, item, f"{path}.{key}")

    visit(root, obj, name)


def namespace(value):
    return len(value) <= 100 and "." in value and all(SLUG.fullmatch(p) for p in value.split("."))


def calendar_date(value):
    parsed = date.fromisoformat(value)
    require(value == parsed.isoformat(), "Use YYYY-MM-DD")
    return parsed


def portfolio(answer, choices, minimum, maximum):
    """Mirror the offline model-response check in src/grade.rs without running code."""
    criteria = {" ".join(c.split()).lower() for c in choices}
    require(3 <= len(criteria) == len(choices) <= 5 and "" not in criteria
            and all("~" not in item for item in criteria),
            "Portfolio needs 3–5 distinct nonempty rubric criteria without ~")
    require(len(answer.encode("utf-8")) <= 65536, "Portfolio exceeds 65536 UTF-8 bytes")
    seen, counts, paragraph = set(), Counter(), []
    qualifying = 0
    for line in [*answer.lower().split("\n"), ""]:
        if line.strip():
            for token in line.split():
                start, end = 0, len(token)
                while start < end and not token[start].isalnum():
                    start += 1
                while end > start and not token[end - 1].isalnum():
                    end -= 1
                if start < end:
                    paragraph.append(token[start:end])
            continue
        normalized = " ".join(paragraph)
        if paragraph and normalized not in seen:
            seen.add(normalized)
            counts.update(paragraph)
            terms = {word for word in paragraph if any(c.isalpha() for c in word)}
            if len(paragraph) >= 12 and len(terms) >= 6:
                qualifying += 1
        paragraph.clear()
    words = sum(counts.values())
    require(minimum == 0 or 90 <= minimum <= 65535, "Portfolio minimum must be at least 90 words")
    require(maximum == 0 or max(120, minimum) <= maximum <= 65535,
            "Portfolio maximum must allow the minimum and a 120-word model")
    require(words >= max(120, minimum) and (not maximum or words <= maximum),
            "Portfolio model must meet the assignment word limits and have at least 120 words")
    require(qualifying >= 3, "Portfolio needs three distinct paragraphs of 12 words with six different letter-bearing terms each")
    require(len(counts) >= 18 and max(counts.values()) <= words // 2,
            "Portfolio model has too much repeated filler")


def exercise(e):
    kind, choices, answer = e["kind"], e.get("options", []), e["solution"]
    for key in ("task", "hint", "feedback", "solution"):
        require(e[key].strip(), f"Empty {key}")
    if kind == "portfolio":
        require(not e.get("starter") and not e.get("expected"),
                "Portfolio uses a blank page and rubric. Remove starter and expected")
        portfolio(answer, choices, e.get("min_words", 0), e.get("max_words", 0))
    else:
        require(not e.get("min_words") and not e.get("max_words"), "Word limits require portfolio exercises")
    if kind in {"pick", "order"}:
        require(all(s.strip() and "~" not in s for s in choices), "Invalid option")
        require(answer in choices if kind == "pick" else sorted(answer.split("~")) == sorted(choices),
                "Solution must match the options")
    files = e.get("files", {})
    if e.get("compare_oracle"):
        require(kind == "pair" and answer.split().count("CX") == 1,
                "compare_oracle needs a two-wire solution with exactly one CX")
    if kind in CODE:
        require(all(SLUG.fullmatch(f) for f in files), "Invalid supporting files")
        if kind == "sql":
            for name, setup in files.items():
                require(setup.strip() and e["expected"].splitlines().count(f"--- {name} ---") == 1,
                        f"Missing SQL setup or expected separator for {name}")
        text = [e["starter"], answer, e.get("tests", ""), *files.values()]
        require(sum(len(t.encode("utf-8")) for t in text) < 96000, "Exercise exceeds runner size limit")
    else:
        require(not files and not e.get("tests"), "Only code exercises may include supporting files or tests")


def lessons(module):
    for course in module["courses"]:
        for chapter in course["chapters"]:
            yield from chapter["lessons"]


def module_checks(m):
    schema("module", m)
    require(namespace(m["id"]) and not m["id"].startswith("org.hallpass."), "Invalid or reserved ID")
    version(m["version"])
    for prop in ("title", "author", "description", "category", "license", "requires"):
        require(m[prop].strip(), f"Empty {prop}")
    require(calendar_date(m["published"]) <= calendar_date(m["revised"]), "Invalid date order")
    for key, constraint in m.get("dependencies", {}).items():
        require(namespace(key) and key != m["id"] and constraint.strip(), f"Invalid dependency {key}")
    seen = set()

    def check_id(kind, obj):
        key = obj["id"]
        require(SLUG.fullmatch(key) and (kind, key) not in seen, f"Invalid or duplicate {kind} ID {key}")
        seen.add((kind, key))

    for a in m.get("assets", []):
        check_id("asset", a)
        require(a["caption"].strip() and a["data"], f"Incomplete asset {a['id']}")
        if a["kind"] == "png":
            b = base64.b64decode(a["data"], validate=True)
            require(b.startswith(b"\x89PNG\r\n\x1a\n") and b[12:16] == b"IHDR" and
                    all(0 < int.from_bytes(b[i:i+4], "big") <= 2048 for i in (16, 20)),
                    f"Invalid PNG header or dimensions for {a['id']}")
        if a["kind"] == "wav":
            import struct
            b = base64.b64decode(a["data"], validate=True)
            require(len(b) > 44, f"Missing WAV samples for {a['id']}")
            ch, hz = struct.unpack_from("<HI", b, 22)
            n = len(b) - 44
            require(ch in (1, 2) and 8000 <= hz <= 48000 and n % (2*ch) == 0 and
                    b[:44] == struct.pack("<4sI8sIHHIIHH4sI", b"RIFF", n+36, b"WAVEfmt ",
                                          16, 1, ch, hz, hz*ch*2, ch*2, 16, b"data", n),
                    f"Invalid PCM WAV for {a['id']}")
        if a["kind"] == "mp4":
            require(base64.b64decode(a["data"], validate=True)[4:8] == b"ftyp", f"Invalid MP4 {a['id']}")
    for course in m["courses"]:
        check_id("course", course)
        require(course["title"].strip() and course["section"] and course["description"]
                and course["chapters"], f"Incomplete course {course['id']}")
        for h in course["chapters"]:
            check_id("chapter", h)
            require(h["title"].strip() and h["lessons"], f"Incomplete chapter {h['id']}")
    for i, lesson in enumerate(lessons(m), start=1):
        require(i <= 2000, "Too many lessons")
        check_id("lesson", lesson)
        check_id("exercise", lesson["exercise"])
        require(lesson["title"].strip() and lesson["body"].strip(), f"Incomplete lesson {lesson['id']}")
        for asset in lesson.get("assets", []):
            require(("asset", asset) in seen, f"Missing asset {asset}")
        for source in lesson.get("sources", []):
            url = urlsplit(source["url"])
            require(url.scheme == "https" and url.hostname, "Use an HTTPS source")
        try:
            exercise(lesson["exercise"])
        except ValueError as error:
            raise ValueError(f"{lesson['id']}: {error}") from error


def git(*args):
    return subprocess.check_output(["git", *args], cwd=ROOT)


def committed(revision, relpath):
    require(re.fullmatch("[0-9a-f]{40}", revision), "Supply a full lowercase commit SHA")
    prefix = git("rev-parse", "--show-prefix").decode().strip()
    return git("cat-file", "blob", f"{revision}:{prefix}{relpath}")


def compatible(old, new):
    a, b = version(old["version"]), version(new["version"])
    keep = 1 if a[0] else 2 if a[1] else 3
    require(a < b and a[:keep] == b[:keep] and (b[3] or a[:3] == b[:3]),
            "Use a higher caret-compatible version or a new module ID")

    def courses(m):
        return {(c["id"], c["project"]) for c in m["courses"]}

    def chapters(m):
        return {h["id"] for c in m["courses"] for h in c["chapters"]}

    def credit(m):
        return {(l["id"], l["exercise"]["id"], l["exercise"]["kind"]) for l in lessons(m)}

    require(courses(old) <= courses(new), "Update removes a course or changes its project flag")
    require(chapters(old) <= chapters(new), "Update removes a chapter")
    require(credit(old) <= credit(new), "Update removes a lesson or changes an exercise ID or kind")


def collect(base=None):
    entries = []
    packages = ROOT / "packages"
    require(packages.is_dir() and not packages.is_symlink(), "Missing packages folder")
    previous = {}
    if base:
        previous = {e["id"]: e for e in load(committed(base, "catalog.json"))["entries"]}
    for path in sorted(packages.iterdir()):
        try:
            data = read(path)
            module = load(data)
            module_checks(module)
            file = f"packages/{module['id']}.json"
            require(path.relative_to(ROOT).as_posix() == file, f"Expected {file}")
            if base and module["id"] in previous:
                old = committed(base, file)
                if old != data:
                    compatible(load(old), module)
            entry = {key: module[key] for key in META}
            entries.append(dict(entry, package=file, sha256=hashlib.sha256(data).hexdigest()))
        except ValueError as exc:
            raise ValueError(f"{path.name}: {exc}") from exc
    require(1 <= len(entries) <= 2000, "Expected 1–2000 packages")
    return encode(dict(format=1, entries=entries))


def encode(catalog):
    schema("catalog", catalog)
    encoded = (json.dumps(catalog, indent=2, ensure_ascii=False) + "\n").encode()
    require(len(encoded) <= MAX, "Catalog exceeds 16 MiB")
    return encoded


def pinned(repo, revision):
    require(re.fullmatch(r"[a-zA-Z0-9-]+/[\w.-]+", repo, re.ASCII)
            and repo.split("/")[-1] not in {".", ".."}, "Provide owner/repository")
    require(not git("rev-parse", "--show-prefix").strip(), "Run release from a standalone registry")
    catalog = load(committed(revision, "catalog.json"))
    schema("catalog", catalog)
    require(catalog["format"] == 1 and 1 <= len(catalog["entries"]) <= 2000, "Invalid release")
    git("merge-base", "--is-ancestor", revision, "HEAD")
    for entry in catalog["entries"]:
        path = f"packages/{entry['id']}.json"
        require(namespace(entry["id"]) and entry["package"] == path, "Invalid package path")
        data = committed(revision, path)
        require(hashlib.sha256(data).hexdigest() == entry["sha256"], f"Bad digest for {path}")
        module = load(data)
        module_checks(module)
        require(all(entry[key] == module[key] for key in META), f"Bad metadata for {path}")
        entry["package"] = f"https://raw.githubusercontent.com/{repo}/{revision}/{path}"
    return encode(catalog)


def check_release(path, repo):
    data = read(path)
    catalog = load(data)
    schema("catalog", catalog)
    require(catalog["entries"], "Empty GitHub catalog")
    parts = catalog["entries"][0]["package"].split("/")
    require(len(parts) == 8, "Expected a pinned GitHub URL")
    require(pinned(repo, parts[5]) == data, "GitHub catalog differs from pinned release")


def main():
    cli = argparse.ArgumentParser(description=__doc__)
    cmds = cli.add_subparsers(dest="action", required=True)
    cmds.add_parser("build", help="Rebuild catalog.json from the local package files")
    check = cmds.add_parser("check", help="Verify package files and the checked-in local catalog")
    check.add_argument("--base", help="Also verify upgrade compatibility with this full commit SHA")
    check.add_argument("--repo", help="Verify catalog.github.json, if present, for owner/repository")
    release = cmds.add_parser("release", help="Write a GitHub-ready copy to catalog.github.json")
    release.add_argument("repo", help="owner/repository")
    release.add_argument("commit", help="40-character package commit")
    args = cli.parse_args()
    output = ROOT / "catalog.json"
    data = collect(getattr(args, "base", None))
    if args.action == "build":
        output.write_bytes(data)
    else:
        require(read(output) == data, "Stale catalog.json. Run python3 catalog.py build")
    release_path = ROOT / "catalog.github.json"
    if args.action == "release":
        require(committed(args.commit, "catalog.json") == data, "Commit the current catalog before release")
        output = release_path
        output.write_bytes(pinned(args.repo, args.commit))
    if args.action == "check" and args.repo and release_path.exists():
        check_release(release_path, args.repo)
    print(f"{output.name} · {len(load(data)['entries'])} verified listing(s)")


if __name__ == "__main__":
    try:
        main()
    except (ValueError, OSError, subprocess.CalledProcessError) as error:
        sys.exit(f"Registry check failed: {error}")
