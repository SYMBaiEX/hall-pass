# Hall Pass module registry

This directory can serve as a standalone GitHub repository. It ships with one offline module, [Field Notes](packages/edu.fieldnotes.json). The eight lessons follow a rain gauge through a power outage, a calibration experiment and a small reporting project. No GitHub account or server is needed to use the bundled catalog.

## Try it on a laptop

Open **Marketplace**, search for **Field Notes** and choose **Install**. Open the module from the same card or from **Learning paths**. To try a file from a checkout, choose **Import module** and select the JSON package. A package contains the lessons, exercises, answer keys, checks and embedded resources. Read the author and license details before you run contributed exercises.

**Refresh** replaces the list of available modules. A failed refresh keeps the previous list. Learners choose when to install, update and remove community modules. Existing local modules and progress remain available without a connection.

## Check a checkout

Use Python 3.10 or later and Git. Run these commands from the directory containing `catalog.py`. They use the standard library and local files.

```sh
python3 -B catalog.py check
python3 -B -m unittest -v test_catalog
```

With the Hall Pass executable on your path, run the app's own checks too.

```sh
hall-pass validate packages/edu.fieldnotes.json
hall-pass check-registry catalog.json
```

[Contributing](CONTRIBUTING.md) covers new packages, updates, tests and the review checklist. The registry tooling and starter template use the [MIT license](LICENSE). Each catalog entry identifies its module's license.

## What the two catalogs do

| File | Who uses it | Package locations |
| --- | --- | --- |
| [catalog.json](catalog.json) | The bundled app and local reviewers | Relative paths such as `packages/edu.fieldnotes.json` |
| `catalog.github.json` | Users of an explicitly configured public GitHub registry | HTTPS URLs under `raw.githubusercontent.com` pinned to one full commit hash |

The catalog stores each package's SHA-256 over its exact UTF-8 bytes, including newlines. The app checks the hash and listing metadata against the downloaded package before installation. Hashes identify content. Choose a trusted registry because its maintainers control the listings and their hashes.

## Maintain a standalone GitHub registry

1. Place **the contents of this directory** at the repository root, including `.github` and `.gitattributes`. Keep the default branch `main` for the workflow shown here. The workflow is inactive when nested inside the Hall Pass app repository.
2. Enable Actions and require review of module submissions. The [validation workflow](.github/workflows/validate.yml) runs for pull requests, pushes to `main` and manual checks. It requests read-only repository access, uses the pinned [checkout v7.0.1 release](https://github.com/actions/checkout/releases/tag/v7.0.1) reviewed December 15, 2026, and executes the catalog checks and tests. Review workflow and validator changes separately from content changes.
3. Merge reviewed packages and their local catalog. From an up-to-date checkout of the merged revision, generate a separate public listing. Substitute the repository's actual owner and name below.

```sh
python3 catalog.py release OWNER/REPOSITORY "$(git rev-parse HEAD)"
python3 catalog.py check --repo OWNER/REPOSITORY
```

4. Review `catalog.github.json` in a separate release PR. The generator only writes a local file. It points to the already committed packages, which lets reviewers validate them before merging the listing. With a connection and public package URLs, run `hall-pass check-registry catalog.github.json`. The automated check compares the release to its pinned revision using local Git history. Keep published revisions reachable. Later content changes can wait for the next release.
5. After merging the listing, launch Hall Pass with the registry URL set. Replace the owner and repository in this example. A commit hash in place of `main` freezes the catalog itself.

```sh
HALL_PASS_REGISTRY=https://raw.githubusercontent.com/OWNER/REPOSITORY/main/catalog.github.json hall-pass
```

For a persistent choice, put the URL alone in `registry-url.txt` under the Hall Pass data directory. On macOS the default location is `~/Library/Application Support/Hall Pass`. `HALL_PASS_HOME` overrides that directory. `HALL_PASS_REGISTRY` takes precedence over the file. Use **Refresh** in Marketplace to load the chosen catalog. Remove the setting and refresh again to return to the bundled list.

The public route requires direct GitHub raw URLs without authentication or redirects. A fresh remote install needs a connection. To move a module to another offline laptop, transfer its package JSON and use **Import module**.

## Update the schema snapshots

For a new Hall Pass contract, compare the generated schemas with the snapshots before adopting them.

```sh
hall-pass schema > schemas/module.schema.json
hall-pass registry-schema > schemas/catalog.schema.json
python3 catalog.py check
python3 -B -m unittest -v test_catalog
```

Update the validator and test fixtures alongside schema changes. A registry upgrade should keep older installed modules and their progress readable.
