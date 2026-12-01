#!/usr/bin/env python3
"""Original cup artwork. Standard library only; run from the repository root."""
import pathlib
import struct
import zlib

ROOT = pathlib.Path('crates/desktop/icons')

def png(size, active, template=False, app=False):
    pixels = bytearray()
    scale = 3
    for y in range(size):
        pixels.append(0)
        for x in range(size):
            samples = []
            for dy in range(scale):
                for dx in range(scale):
                    u, v = (x + (dx+.5)/scale)/size*36, (y+(dy+.5)/scale)/size*36
                    # A broad bowl, open rim, curved handle and low saucer.
                    bowl = 6 <= u <= 25 and 10 <= v <= 27 and ((u-15.5)/10)**2 + ((v-15)/13)**2 <= 1.3
                    inner = 8.5 < u < 22.5 and 12.5 < v < 24.5 and ((u-15.5)/7.5)**2 + ((v-15)/10.5)**2 < 1.2
                    handle = u > 24.5 and ((u-26)/6)**2+((v-17)/6.5)**2 <= 1 and ((u-26)/3.5)**2+((v-17)/4)**2 >= 1
                    ink = (bowl and (not inner or (active and v >= 14))) or handle or (5 <= u <= 27 and 29 <= v <= 31)
                    if ink:
                        samples.append((0,0,0,255) if template else (255,255,255,255))
                    elif app:
                        samples.append((31,92,96,255))
                    elif not template and (bowl or (4 <= u <= 28 and 28 <= v <= 32) or ((u-26)/7)**2+((v-17)/7.5)**2 <= 1):
                        samples.append((28,64,67,255))
                    else:
                        samples.append((0,0,0,0))
            pixels.extend(round(sum(p[c] for p in samples)/len(samples)) for c in range(4))
    def chunk(kind, data):
        return struct.pack('>I',len(data))+kind+data+struct.pack('>I',zlib.crc32(kind+data))
    return b'\x89PNG\r\n\x1a\n'+chunk(b'IHDR',struct.pack('>2I5B',size,size,8,6,0,0,0))+chunk(b'IDAT',zlib.compress(pixels,9))+chunk(b'IEND',b'')

ROOT.mkdir(exist_ok=True)
for active, name in [(False,'empty'),(True,'full')]:
    (ROOT/f'{name}-template.png').write_bytes(png(36,active,True))
    (ROOT/f'{name}-template-18.png').write_bytes(png(18,active,True))
    (ROOT/f'{name}.png').write_bytes(png(36,active))
(ROOT/'icon.png').write_bytes(png(512,True,app=True))
data=png(256,True,app=True)
(ROOT/'icon.ico').write_bytes(struct.pack('<3H',0,1,1)+struct.pack('<4B2H2I',0,0,0,0,1,32,len(data),22)+data)
# Modern icns supports PNG representations; no host icon tools required.
chunks=b''
for kind, size in [(b'ic07',128),(b'ic08',256),(b'ic09',512)]:
    data=png(size,True,app=True)
    chunks+=kind+struct.pack('>I',len(data)+8)+data
(ROOT/'icon.icns').write_bytes(b'icns'+struct.pack('>I',len(chunks)+8)+chunks)
