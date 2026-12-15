"""Regenerate the two original companion recordings for Hall Pass.

uv run --with pillow==13.0.0 --with imageio-ffmpeg==0.8.2 scripts/make_media.py
The app and the curriculum assembler use the checked-in files directly.
"""
import math
import pathlib
import struct
import wave
import imageio_ffmpeg
from PIL import Image, ImageDraw, ImageFont

ROOT = pathlib.Path(__file__).resolve().parents[1]
OUT = ROOT / 'curriculum/media'
OUT.mkdir(exist_ok=True)
FONT = ROOT / 'Vendor/Alegreya/Alegreya.ttf'
INK, PAPER, GOLD, MUTED, MINT = '#111620', '#ebedf4', '#f2ca79', '#abb9cc', '#84d7b2'


def movie():
    """Run binary search once. Every video frame is drawn from its state."""
    numbers = [2, 5, 9, 12, 18, 25, 31, 36, 40, 47, 58, 61, 66, 72, 81]
    target = 58
    lo, hi = 0, len(numbers)
    fps, states = 20, []
    while lo < hi:
        mid = (lo + hi) // 2
        n = numbers[mid]
        note = f'{n} matches. Return index {mid}.'
        if n < target:
            note = f'{n} is too small. Move the left edge to {mid + 1}.'
        elif n > target:
            note = f'{n} is too large. Move the right edge to {mid}.'
        states.append((lo, hi, mid, note))
        if n == target:
            break
        if n < target:
            lo = mid + 1
        else:
            hi = mid
    video = imageio_ffmpeg.write_frames(
        str(OUT / 'halves.mp4'), (1280, 720), fps=fps, codec='libx264',
        output_params=['-movflags', '+faststart', '-threads', '1'], quality=8)
    video.send(None)
    fonts = {n: ImageFont.truetype(str(FONT), n) for n in [26, 32, 36, 48, 60]}
    previous = (0, 15, 7)
    for i, (lo, hi, mid, note) in enumerate(states):
        for tick in range(4 * fps):
            img = Image.new('RGB', (1280, 720), INK)
            d = ImageDraw.Draw(img)

            def label(x, y, text, size=32, color=PAPER, anchor="lm"):
                d.text((x, y), text, fill=color, font=fonts[size], anchor=anchor)

            t = min(tick / 18, 1)
            t = t * t * (3 - 2 * t)
            left, right, current = [65 + 77 * (a + t * (b - a))
                                    for a, b in zip(previous, (lo, hi, mid))]
            label(65, 64, 'HALL  PASS     /     ALGORITHMS', 26, MINT)
            label(1218, 64, f'PROBE   {i + 1}   /   {len(states)}', 26, MUTED, 'rm')
            label(65, 152, f'Find {target} in a sorted shelf', 60)
            label(65, 222, f'Search indices {lo} through {hi - 1}.   The right edge {hi} stays outside.', 36, MUTED)
            for j, n in enumerate(numbers):
                x = 65 + j * 77
                sel = mid == j and tick >= 18
                d.rounded_rectangle([x, 340, x+70, 420], 10, GOLD if sel else '#263449' if left <= x < right else '#181f29')
                label(x+35, 380, str(n), 36, INK if sel else PAPER if left <= x < right else MUTED, 'mm')
                label(x+35, 450, str(j), 26, MUTED, 'mm')
            d.line([left, 485, right-7, 485], MINT, width=5)
            d.polygon([(current+35, 333), (current+22, 313), (current+48, 313)], GOLD)
            label(current+35, 285, 'mid', 26, GOLD, 'mm')
            if tick >= 18:
                label(65, 552, f'Floor of ({lo} + {hi}) / 2   =   {mid}', 32, MINT)
                label(65, 618, note, 48)
            d.rectangle([0, 713, int(1280*(i + tick / (4 * fps))/len(states)), 720], GOLD)
            video.send(img.tobytes())
        previous = (lo, hi, mid)
    video.close()


def tones():
    """Six seconds of original sine tones, quiet peaks and 30 ms fades."""
    hz = 16000
    with wave.open(str(OUT / 'intervals.wav'), 'wb') as f:
        f.setparams((1, 2, hz, 0, 'NONE', 'uncompressed'))
        for chord in [(220,), (330,), (220,330), (220,), (440,), (220,440)]:
            for i in range(hz):
                t = i / hz
                fade = max(0, min(t, 0.92-t, 0.03)) / 0.03
                v = sum(math.sin(2*math.pi*freq*t) for freq in chord) / len(chord)
                f.writeframesraw(struct.pack('<h', round(6800 * v * fade)))


if __name__ == '__main__':
    movie()
    tones()
