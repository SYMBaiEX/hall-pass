# Hall Pass Marketplace

## Implementation brief

Make Hall Pass a client that starts with zero installed paths. Move the eight official paths, Field Notes, their authoring sources and validation tools into [Hall Pass Marketplace](https://github.com/SYMBaiEX/hall-pass-marketplace). Let contributors propose lessons by pull request. Index reviewed packages automatically. Require an explicit choice before installing a path or updating a Mac package. Verify every download, preserve existing credit and drafts, and let a learner remove and reinstall a path without losing work. A clean build must be reproducible with no developer-specific paths. An installed Mac app must work without Git, a source checkout or a network connection after installation.

## What travels where

| Surface | What it stores | How it changes |
| --- | --- | --- |
| Marketplace repository | Authoring sources, curricula, media, packages, schemas and indexes | [Contributor PR](https://github.com/SYMBaiEX/hall-pass-marketplace/blob/main/CONTRIBUTING.md) with validation and version checks |
| Client repository | Reader, grader, Marketplace UI, tooling and [revision lock](../marketplace.lock) | A reviewable change to one small lock file promotes a catalog revision |
| Mac app | Runtimes and compact sync metadata for replaying progress, including for removed paths | Startup, periodic or manual refresh reads the published listings. Only Install or Update fetches a package |
| Mac data folder | Installed modules shared by profiles using that folder, receipts and cached listings | Remove a path to clear it from the library. Reinstall to reopen saved work |
| Hosted service | Protected catalog, lessons and assets from one pinned build | The build checks the catalog digest and each package digest before generating study data |
| Web browser | Path choices for one account in this browser | Install selects a path. Lessons load on demand. Hosted content follows the deployed revision. Offline download saves the selected material separately |

A path is the package boundary. A package may contain one course or a sequence of courses and projects. Installing one path never enrolls the learner in another. Progress can sync independently of installation. Opening a link to an uninstalled path offers the install first. The separate classroom pilot uses its assigned material.

The Mac sync projection includes IDs, course and path titles, project and certificate flags, versions, exercise kinds, XP and revision hashes. It contains no lesson text, exercises, solutions or course media. This lets the client replay a remote completion even when that path is absent locally. Mac builds and the gateway share stable credit keys. A newly published path can be studied locally before Cloud adds that revision. Work completed before that promotion stays local. For private forks, use a distinct package ID to keep local drafts separate from public course credits.

## Prepare a client checkout

From the root of this repository, use Git and Python 3.10 or later.

```sh
python3 -B scripts/marketplace.py setup
python3 -B scripts/marketplace.py verify
```

Setup checks out the locked commit in the build cache and atomically sets the ignored relative symlink `marketplace`. It leaves the target files untouched if you switch links. A real directory at that location blocks replacement. The app and source archives exclude this tree. Cargo reads local inputs only for the sync projection. A CLI-only build with `--no-default-features` can run without a Marketplace checkout.

## Develop both repositories

Use a sibling checkout for edits. Skip the clone if the sibling already exists. Run these commands in the client root.

```sh
git clone https://github.com/SYMBaiEX/hall-pass-marketplace.git ../hall-pass-marketplace
python3 -B scripts/marketplace.py link ../hall-pass-marketplace
HALL_PASS_MARKETPLACE_DIR="$PWD/marketplace" cargo run --release
```

The environment override explicitly trusts the linked directory as a publisher. Only use your own trusted checkout. Rebuild the local catalog in the content repository after edits, refresh Marketplace in the app, and select the updated path. Run setup again to return to the pinned build. For an isolated CLI preview, use a temporary home.

```sh
(
  export HALL_PASS_HOME="$(mktemp -d)"
  export HALL_PASS_MARKETPLACE_DIR="$PWD/marketplace" HALL_PASS_OFFLINE=1
  target/release/hall-pass marketplace list
  target/release/hall-pass marketplace install org.hallpass.general
  target/release/hall-pass list
  target/release/hall-pass marketplace remove org.hallpass.general
)
```

## Promote a revision

1. Follow the [authoring guide](AUTHORING.md). Preserve credit IDs and raise the package version. Submit in the content repository. Its checks inspect the packages without executing a contributor's lessons.
2. After merge, wait for [publication](https://github.com/SYMBaiEX/hall-pass-marketplace/actions/workflows/publish.yml). The [public index](https://raw.githubusercontent.com/SYMBaiEX/hall-pass-marketplace/published/catalog.github.json) points at package files by full commit and SHA-256. Failed publication leaves the prior index available. The publisher and local disk are trusted. Digests check integrity, and the local receipts carry no independent signature.
3. Update a clean sibling checkout to the published main revision. From the client root, run the commands below. The update compares local data with both the GitHub revision and published index before writing the lock. Check the lock diff and submit it with any required client changes. Keep the reviewed commit reachable.

```sh
git -C ../hall-pass-marketplace switch main
git -C ../hall-pass-marketplace pull --ff-only
python3 -B scripts/marketplace.py link ../hall-pass-marketplace
python3 -B scripts/marketplace.py update
python3 -B scripts/marketplace.py verify
git diff -- marketplace.lock
npm test --prefix website
python3 -B scripts/test-marketplace.py
node --test scripts/test-web-marketplace.cjs
cargo test --release --locked
```

For the desktop release, run [the packaging and offline drills](VERIFICATION.md). To reproduce a previous build, use its client commit and run setup again. A build rollback does not remove installed work. Correct a bad package by publishing a higher version with the same credit IDs.
