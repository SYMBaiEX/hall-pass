# Hall Pass Labs

Run `sh website/sync.sh` from the checkout to copy the current product screenshots and demo into the static site. Preview with `python3 -m http.server 8080 --directory website/public`.

The Vercel project `hall-pass` builds `website/` with access to shared files in the repository. Only `website/public/` goes live on [Hall Pass Labs](https://hallpasslabs.com). The separate `hall-pass-music` project serves only `music-auth/` on [the Spotify callback domain](https://auth.hallpasslabs.com/spotify/callback). Both projects use the GitHub integration and production branch `main`. GitHub Actions runs independent checks. No deployment tokens belong in the repository.

After updating the curriculum, refresh the matching figures in the home page. After updating product images, run the sync script to verify the tour locally.
