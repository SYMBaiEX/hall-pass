# Hall Pass Labs

![Hall Pass Labs cube](Preview.png)

Use the [silver SVG](HallPass.svg) on dark surfaces and the [one-color SVG](HallPass-Ink.svg) for light surfaces and print. Both are transparent. The [silver PNG](HallPass.png) and [black PNG](HallPass-Ink.png) are 2048 px square.

## Construction

The L runs from the left shoulder of the H to the front corner and back up to the right shoulder of the P. Each face has its own named path on a 448-unit square. The strokes are 102 units wide. The middle bars both run from 173 to 275. Leave the seams open so the three letters stay distinct in a single ink.

## App icon

Open [HallPass.icon](HallPass.icon) in Icon Composer to edit the three layers and the graphite background. Keep each SVG on its full 1024 px canvas to preserve alignment. The Mac packager compiles the document into an asset catalog and a legacy icon. Machines without Icon Composer use the [rendered PNG](../AppIcon.png).

The website uses the [favicon](../AppIcon.svg) in browser tabs and the [180 px icon](TouchIcon.png) for the Home Screen. Run `sh website/sync.sh` from the repository root to refresh the public and signed-in copies after changing artwork.
