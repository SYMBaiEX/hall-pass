"""Reproduce the GE11 timbre exercise with the Python standard library."""
import math
import struct
import wave
from pathlib import Path

RATE = 24000
PARTIALS = ((1,), (1, 0.50, 0.25, 0.125), (1, 0, 0.38, 0, 0.19))


def render():
    for weights in PARTIALS:
        for beats in (1, 1, 2):
            # End each note just short of the beat. Soften both ends to prevent clicks.
            frames = beats * RATE // 2
            voiced = frames - RATE // 20
            for i in range(frames):
                env = max(0, min(1, i / 240, (voiced - i) / 960))
                phase = 2 * math.pi * 330 * i / RATE
                y = sum(w * math.sin(h * phase) for h, w in enumerate(weights, 1))
                yield struct.pack('<h', round(12000 * y * env / sum(weights)))


if __name__ == '__main__':
    with wave.open(str(Path(__file__).resolve().parents[1] / 'curriculum/media/motif.wav'), 'wb') as out:
        out.setparams((1, 2, RATE, 0, 'NONE', 'not compressed'))
        out.writeframes(b''.join(render()))
