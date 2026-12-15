## Registry release

Record the public owner/repository, the full merged package commit and affected module IDs and versions. Link the content reviews and explain any removals or rollbacks.

- [ ] The diff contains the generated `catalog.github.json`.
- [ ] `python3 catalog.py check --repo OWNER/REPOSITORY` passed.
- [ ] `hall-pass check-registry catalog.github.json` verified public packages.
- [ ] Every listed package points to the reviewed revision and the expected repository.
- [ ] I tested refresh, manual installation and offline reopening in a temporary profile.
