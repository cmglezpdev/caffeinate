#!/usr/bin/env python3
"""Menu bar cups. Standard library only; run from the repository root.

The app icon and status dots come from SVG files through scripts/render-icons.sh.
"""
import math
import pathlib
import struct
import zlib

ROOT = pathlib.Path('crates/desktop/icons')

SIZE = 36
FRAMES = 8

def steam(u, v, frame, width):
    """Opacity of the wisps. The wave climbs one full period in FRAMES frames."""
    for x, top in [(9.5, 3), (15.5, .5), (21.5, 3)]:
        if top <= v <= 11.5:
            phase = 2*math.pi*(v/10 + frame/FRAMES + .25)
            slope = 1.3*2*math.pi/10*math.cos(phase)
            if abs(u - x - 1.3*math.sin(phase)) <= width/2*math.hypot(1, slope):
                return .35 + .65*(v - top)/(11.5 - top)
    return 0

def rows(active, template, frame=0):
    pixels = bytearray()
    scale = 3
    for y in range(SIZE):
        pixels.append(0)
        for x in range(SIZE):
            samples = []
            for dy in range(scale):
                for dx in range(scale):
                    u, v = x + (dx+.5)/scale, y + (dy+.5)/scale
                    wisp = active and steam(u, v, frame, 2.2)
                    edge = active and not template and steam(u, v, frame, 4.2)
                    v -= 3 if active else -2 # A full cup leaves room for the steam; an empty one sits centered.
                    # A broad bowl, open rim, curved handle and low saucer.
                    bowl = 6 <= u <= 25 and 10 <= v <= 27 and ((u-15.5)/10)**2 + ((v-15)/13)**2 <= 1.3
                    inner = 8.5 < u < 22.5 and 12.5 < v < 24.5 and ((u-15.5)/7.5)**2 + ((v-15)/10.5)**2 < 1.2
                    handle = u > 24.5 and ((u-26)/6)**2+((v-17)/6.5)**2 <= 1 and ((u-26)/3.5)**2+((v-17)/4)**2 >= 1
                    ink = (bowl and (not inner or (active and v >= 14))) or handle or (5 <= u <= 27 and 29 <= v <= 31)
                    if ink:
                        samples.append((0,0,0,255) if template else (255,255,255,255))
                    elif not template and (bowl or (4 <= u <= 28 and 28 <= v <= 32) or ((u-26)/7)**2+((v-17)/7.5)**2 <= 1):
                        samples.append((28,64,67,255))
                    elif wisp:
                        samples.append((*((0,0,0) if template else (255,255,255)),round(255*wisp)))
                    elif edge:
                        samples.append((28,64,67,round(255*edge)))
                    else:
                        samples.append((0,0,0,0))
            pixels.extend(round(sum(p[c] for p in samples)/len(samples)) for c in range(4))
    return pixels

def png(active, template):
    """A full cup is a strip of steam frames, stacked top to bottom."""
    frames = FRAMES if active else 1
    pixels = b''.join(rows(active, template, frame) for frame in range(frames))
    def chunk(kind, data):
        return struct.pack('>I',len(data))+kind+data+struct.pack('>I',zlib.crc32(kind+data))
    return b'\x89PNG\r\n\x1a\n'+chunk(b'IHDR',struct.pack('>2I5B',SIZE,SIZE*frames,8,6,0,0,0))+chunk(b'IDAT',zlib.compress(pixels,9))+chunk(b'IEND',b'')

ROOT.mkdir(exist_ok=True)
for active, name in [(False,'empty'),(True,'full')]:
    (ROOT/f'{name}-template.png').write_bytes(png(active,True))
    (ROOT/f'{name}.png').write_bytes(png(active,False))
