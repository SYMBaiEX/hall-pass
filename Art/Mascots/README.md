# Hall Pass mascot studies

Open [Meet the crew](index.html) locally in a browser. Pick a character to see
the installer at scale and the character at 36 px. Use the arrow keys to browse,
Escape to return, and the stars to save a shortlist in this browser. The board
uses local assets and works offline. Favorites last as long as local storage
is available for the file. The names are working titles.

[Full lineup](lineup.png) · [Web motion study](motion.mp4) · [Finder capture](../../docs/screens/installer.png)

## Shortlist

- **01 Kip** carries the original wave forward. The scarf gives a recognizable
  silhouette and a direction of travel, even without the visor expression. Use
  the full figure for welcomes and reserve the helmet for small sizes.
- **14 Fold** ties the name to an actual paper pass. The punched stripe and
  folded wing could work in two inks on a shirt. It needs a separate expressive
  pose for feedback. The paper shape alone reads better than the tiny eye.
- **13 Byte** can communicate with pixels, even without sound. It suits an
  editor or first successful run. The keyboard detail disappears at small sizes.
- **08 Luma** has room for a distinctive light pattern and fluid movement.
  The wings suit a wide banner better than a square toolbar button.

The Hall Pass cube stays the primary mark. The crew is a casting exercise.
The character actions in the gallery are ideas for future interactions.

## Reproduce a proof

From the repository root on macOS, put a study number after the output folder.

```sh
mkdir -p .build/mascot-proof
swift scripts/dmg-background.swift .build/mascot-proof 14
open .build/mascot-proof/install.png
```

The renderer outputs 1× and 2× plates. No argument selects Kip. Zero omits
the character for the gallery base. The three transparent sheets are 1536 ×
1024 px with six 512 px cells each, in row order. Finder adds the icons and
labels. The clean Finder capture in window.png and the guide screenshot use
the same layout. Recapture both if the layout changes and match the centers
in website/installer.css. The animation is a demonstration of the copy gesture
on the web. The actual disk uses Finder's static background.

## Artwork

The built-in imagegen tool generated the three character sheets and
[orbital background](../Installer/dawn.png). The original installer’s
sunrise.webp and its attribution are retained separately.

### Character sheet direction

Create a premium character designer's contact sheet for Hall Pass Labs, an offline programming school. Wide 3:2 landscape sheet, exactly SIX different full-body small 3D character maquettes on perfectly transparent background. Arrange precisely THREE equal columns x TWO equal rows on invisible square cells. Each character centered at the exact center of its cell, with clean 12 percent padding on every side, every character separate, no cutoff. No floor, no cast shadows, no backdrop, NO TEXT, no typography, no dividers, no numbers, no watermark, no confetti or surrounding objects. Exceptional art direction like limited edition Japanese designer toys. Expressive poses and clear bold highly distinctive graphic silhouettes even as tiny icons. Crisp industrial design details, hand-crafted tactile materials, gorgeous softbox lighting, warm amber edge from right, cool fill from left, smooth bevels, high-end macro octane renders. A family palette of pearl porcelain, midnight navy, mandarin orange and ice blue with one secondary accent per character. Give each character their own face and genuinely different anatomy, with soul, curious and slightly mischievous.

#### Exploration A

six ways to interpret an astronaut. Top row left to right: 1. floating chibi astronaut pilot in white pressure suit, giant reflective midnight spherical visor showing two glowing happy golden arc eyes, tiny smile, bold orange stripe, paw waving, bright orange scarf flying behind; 2. human young Black woman space engineer with a big fluffy curly puff hair bun, bright saffron coverall, copper goggles on forehead, holding a folded star map; 3. walking vintage 1960s space suit with a round brass porthole helmet and tiny teal eyes, chunky blue gloves, huge boots. Bottom row left to right: 4. shy little ghost-like figure in a translucent glass bell helmet and midnight hooded cloak with tiny gold star clasp; 5. energetic acrobatic streamlined pearl racing pilot with long swept wing ear fins, chrome cobalt visor, flashes a peace sign, leaping; 6. plump orange padded puffer astronaut nearly spherical with a narrow horizontal black face window and a single antenna with a red ball.

#### Exploration B

six cosmic animal sidekicks. Top row left to right: 1. clever red fox cub in a cropped ivory flight jacket with fluffy comet-shaped tail, goggles up, winking; 2. wide, smiling floating blue manta ray with underside amber bioluminescence, tiny star freckles, trailing ribbon tail, wings out; 3. extra chubby, serious amber-eyed snowy owl perched on a closed navy textbook with bookmark, aviator headphones. Bottom row left to right: 4. gentle pink axolotl in a white space suit bubble helmet, bright coral frills, suspended in zero gravity; 5. industrious chunky golden orange and dark blue space bumblebee with translucent solar panel wings, big protective glasses, tiny tool belt; 6. adventurous white snowy mountain goat kid with retro curved horns, little orange expedition backpack, hooves up climbing.

#### Exploration C

six sentient objects relating to coding, learning and space. Top row left to right: 1. little walking vintage cream CRT terminal computer, mint green pixel wink and smile on screen, orange sneakers, keyboard belly; 2. square white origami paper bird made from a folded hall pass ticket with an orange perforated stripe, navy single dot eye, airborne; 3. cute little glowing amber miniature sun, with chunky scalloped corona and a single tilted navy hula hoop orbit like Saturn, simple joyous face. Bottom row left to right: 4. squat mobile blue NASA rover with six chunky black wheels, curious articulated binocular head, orange antenna flag; 5. floating cute large open hardcover navy book creature with flapping ivory page wings, a face on the gold spine and ribbon bookmark tail; 6. floating triangular deep navy obsidian shard space spirit with two piercing gentle amber eyes and three separated pixel-like smaller cubes orbiting as its crown.

### Dawn

Create only a photographic space background plate for a premium Mac application installer window. Landscape 4:3. This image MUST have the upper 72 percent as very dark almost black midnight blue empty star field, with a sparse sprinkling of pin-sharp tiny stars. At the very bottom a huge Earth seen from orbit, cloud bands and sparkling orange city light networks across the dark surface with very crisp, intensely detailed shallow-angle satellite photography, curved horizon crest at 78 percent from the TOP of frame. A dramatic brilliant tiny white hot rising sun just visible at the very horizon, offset to the right at 68% across the width, a thin vivid electric blue atmospheric rim over the earth melting into liquid amber orange at the sun. Deep indigo and subtle lavender on the left. Majestic, realistic, exceptional large format astrophotography, fine film grain, high contrast. Restrained anamorphic sun flare only near the horizon. No astronaut, no characters, no planets above the horizon, NO lettering, graphics, UI, watermarks, no framing or borders. The entire upper three quarters MUST be very dark empty space.
