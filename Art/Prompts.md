# Hall Pass illustrations

## Default

The [Hall Pass Labs mark](Brand/HallPass.svg) folds an L across the front rim above the H and P. The three faces share the same stroke width, with an open seam between each pair. The [brand guide](Brand/README.md) includes the single-color version and [Icon Composer document](Brand/HallPass.icon).

The [native artwork](../src/ui/artwork.rs) renders the mark and eight subject illustrations. Optional grain is generated locally. See [Learning paths](../docs/screens/paths.png).

## Navigation artwork

The [sidebar](../src/ui/sidebar_art.rs) has eight original vector symbols per theme. The selected row uses brighter inlays. A small landscape above the path title changes with the palette. Compare [Default](../docs/screens/home.png) with [Blue](../docs/screens/blue.png).

## Progress artwork in every theme

The [lesson dial](../src/ui/orbit.rs) combines a projected globe with a live ring of lesson marks. The [medal drawings](../src/ui/insignia.rs) combine nine original vector motifs with five outlines and engraved tier marks. The [sheet](../docs/screens/medals.png) shows the earned artwork. The app renders each badge separately and caches the earned, next and locked versions. The streak, reward and profile views reuse the same drawings. Additional emblems mark a personal streak record, a certificate and the four leagues.

## Blue and the other original themes

The original item sheet was created with the built-in image_gen tool. Hall Pass displays the four items through equal viewports. The original prompt follows.

## items.png

Use case: illustration-story. A square sprite sheet, precise two by two arrangement of four polished magical item icons for a premium pixel art RPG learning app, perfectly equal quadrants, each subject completely isolated and centered in its quadrant, occupying 70% of its cell with generous empty padding. Plain completely solid extremely dark almost black navy #10131c background across entire sheet. No boundaries or lines between cells. Chic detailed 16-bit pixel art with bold distinct stepped edges, visible square clusters, rich shadows, bright highlights. TOP LEFT: a cute friendly hooded apprentice hero head portrait in a deep blue cloak with golden trim and two bright gold eyes in a shadowed face, small golden star on hood. TOP RIGHT: glowing open gold-trimmed wooden treasure chest filled with gold coins, a few shining star sparkles. BOTTOM LEFT: a single iconic golden admission ticket at a gentle diagonal angle, scalloped ends and one big embossed dark five-point star in middle, tiny glints. BOTTOM RIGHT: rolled ivory parchment diploma tied with red ribbon and gold wax seal, angled up right, golden glints. Absolutely no words or letters, no text, no lines, no watermark.
