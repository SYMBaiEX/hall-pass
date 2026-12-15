# Hall Pass Labs

Run `sh website/sync.sh` from the checkout to compile the modules into a course index and individual lesson files and copy the native screenshot tour, demo and typefaces. Use a static server with clean URLs such as `npx serve website/public`. Edit source files in `website/`. Generated data and media are ignored.

The Vercel project `hall-pass` builds `website/` with access to shared files in the repository. Only `website/public/` goes live on [Hall Pass Labs](https://hallpasslabs.com). The separate `hall-pass-music` project serves only `music-auth/` on [the Spotify callback domain](https://auth.hallpasslabs.com/spotify/callback). Both projects use the GitHub integration and production branch `main`. GitHub Actions runs independent checks. No deployment tokens belong in the repository.

Browser practice stores lesson IDs in local storage. All solutions are public. A future verified track would require a separate service with user accounts, fresh assessment tasks, server-side evaluation in isolated workers, independent review and signed, revocable credentials. Local completions must never confer verified credit. A potential subscription could cover assessment and hosted services while leaving the desktop app and curriculum free.
