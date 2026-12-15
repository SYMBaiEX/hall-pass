"""Refresh documentation from completed native test profiles. See docs/GALLERY.md."""
import argparse
from pathlib import Path
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[1]
SCREENS = ROOT / "docs/screens"


def profile(directory):
    if not all((directory / name).is_file() for name in (".test-profile", "complete")):
        raise SystemExit(f"Expected a completed native test profile at {directory}")
    return directory


def captures(evidence, matrix):
    def scenario(name):
        return profile(Path((evidence / name).read_text().splitlines()[0]))

    flow = scenario("navigation")
    for name in ("sidebar-collapsed", "sidebar-drawer", "finder", "course-search", "course-filter", "narrow-finder", "narrow-courses"):
        yield name, flow / f"{name}.png"
    player = scenario("music")
    yield "workspace-settings", player / "music-settings.png"
    yield "music", player / "music-0-1320-off.png"
    yield "narrow-moods", player / "music-0-480-moods.png"
    yield "spotify-tracks", player / "music-0-1320-tracks.png"
    yield "music-library", player / "music-0-1320-library.png"
    yield "music-player", player / "music-0-1320-hover.png"
    yield "narrow-music", player / "music-1-480-plain.png"
    yield "music-queue", player / "music-0-840-queue.png"
    yield "music-playlist", flow / "playlist-apple.png"
    appearance = scenario("appearance")
    for name in ("medals", "settings", "ambient", "bronze", "typography", "dashboard-settings",
                 "path-tab", "reward-tab", "studio", "restored-theme", "first-principles", "warmup"):
        yield name, appearance / f"{name}.png"
    yield "home", appearance / "original.png"
    for i, theme in enumerate(("blue", "parchment", "evergreen", "glacier", "iris", "contrast"), 1):
        yield theme, appearance / f"scheme-{i}.png"
    for style in ("Studio", "Terminal"):
        yield f"default-{style.lower()}", appearance / f"scheme-0-{style}.png"

    matrix = profile(matrix)
    for name in ("paths", "map", "courses", "syllabus", "lesson", "code", "report", "results",
                 "practice", "market"):
        yield name, matrix / f"1320x890-{name}.png"
    for name in ("profile", "awards", "certificates", "notebook", "writing"):
        yield f"empty-{name}", matrix / f"1320x890-{name}.png"
    labs = sorted(matrix.glob("1320x890-lab-*.png"))
    if len(labs) != 20:
        raise SystemExit("Expected 20 exercise types at 1320 × 890")
    for path in labs:
        yield path.stem.removeprefix("1320x890-"), path
    for name in ("awards", "paths", "market", "colors", "ambient", "results", "menu", "subjects", "answer"):
        yield f"narrow-{name}", matrix / f"480x440-{name}.png"
    yield "paths-end", matrix / "480x440-paths-end.png"
    yield "narrow-files", matrix / "files-menu.png"
    yield "portrait-syllabus", matrix / "520x940-syllabus.png"

    standard = scenario("standard")
    for name in ("profile", "awards", "certificates", "pinned", "hover", "failed-submission", "level-up"):
        yield name, standard / f"{name}.png"
    academy = scenario("all")
    for name in ("guide", "plan", "notebook", "rubric", "writing", "writing-pass"):
        yield name, academy / f"{name}.png"
    yield "all-paths", academy / "profile.png"
    yield "advanced-awards", academy / "awards.png"
    yield "binary-search", academy / "cs05-probe-film.png"
    yield "intervals", academy / "ge05-hear-a-ratio.png"
    yield "pipeline", academy / "cs07-distributed-clocks.png"
    engineering = scenario("engineering")
    yield "engineering-profile", engineering / "profile.png"
    yield "vibe-retry", engineering / "retry.png"
    yield "vibe-success", engineering / "prompt-card.png"
    yield "agent-project", engineering / "helper.png"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("evidence", type=Path, help="Output directory printed by scripts/verify.sh")
    parser.add_argument("matrix", type=Path, help="Default resize profile listed in the gallery guide")
    args = parser.parse_args()
    images = dict(captures(args.evidence, args.matrix))
    missing = [path for path in images.values() if not path.is_file()]
    if missing:
        raise SystemExit(f"Missing captures: {missing}")
    # Keep the historical comparison under screens/before intact.
    with tempfile.TemporaryDirectory(dir=SCREENS.parent) as stage:
        for name, source in images.items():
            size = 900 if name.startswith("narrow-") else 1320
            subprocess.run(["sips", "-Z", str(size), str(source), "--out", f"{stage}/{name}.png"],
                           check=True, stdout=subprocess.DEVNULL)
        SCREENS.mkdir(exist_ok=True)
        for path in Path(stage).iterdir():
            path.replace(SCREENS / path.name)
    print(f"Updated {len(images)} screenshots in {SCREENS}")


if __name__ == "__main__":
    main()
