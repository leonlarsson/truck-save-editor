"""Joins two pictures of the same view into one: the left half of the first and the right half of
the second, cropped to a box, with a thin line between (a before and after in one picture, for
release notes). Plain Python, no libraries: reads and writes 8-bit RGB or RGBA PNGs.

    python3 -I scripts/split-picture.py <left.png> <right.png> <out.png> <x0> <y0> <x1> <y1> [split]

`split` is where the line falls, as a share of the width (0.5, the middle, unless given): moved
off a label it would cut through.
"""

import struct
import sys
import zlib


def read_png(path):
    data = open(path, "rb").read()
    at, idat, width, height, colour_type = 8, b"", 0, 0, 2
    while at < len(data):
        (length,) = struct.unpack(">I", data[at : at + 4])
        kind, body = data[at + 4 : at + 8], data[at + 8 : at + 8 + length]
        at += 12 + length
        if kind == b"IHDR":
            width, height, _, colour_type = struct.unpack(">IIBB", body[:10])
        elif kind == b"IDAT":
            idat += body
    channels = 4 if colour_type == 6 else 3
    raw, stride, rows, previous, at = zlib.decompress(idat), width * channels, [], bytearray(width * channels), 0
    for _ in range(height):
        kind, line = raw[at], bytearray(raw[at + 1 : at + 1 + stride])
        at += 1 + stride
        for i in range(stride):
            left = line[i - channels] if i >= channels else 0
            up = previous[i]
            up_left = previous[i - channels] if i >= channels else 0
            if kind == 1:
                line[i] = (line[i] + left) & 255
            elif kind == 2:
                line[i] = (line[i] + up) & 255
            elif kind == 3:
                line[i] = (line[i] + (left + up) // 2) & 255
            elif kind == 4:
                guess = left + up - up_left
                nearest = min((abs(guess - left), 0, left), (abs(guess - up), 1, up), (abs(guess - up_left), 2, up_left))
                line[i] = (line[i] + nearest[2]) & 255
        rows.append(line)
        previous = line
    # Each row as RGB.
    return [bytes(b for p in range(width) for b in row[p * channels : p * channels + 3]) for row in rows]


def write_png(path, rows):
    height, width = len(rows), len(rows[0]) // 3
    raw = b"".join(b"\x00" + row for row in rows)

    def chunk(kind, body):
        return struct.pack(">I", len(body)) + kind + body + struct.pack(">I", zlib.crc32(kind + body) & 0xFFFFFFFF)

    header = struct.pack(">IIBBBBB", width, height, 8, 2, 0, 0, 0)
    open(path, "wb").write(b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", header) + chunk(b"IDAT", zlib.compress(raw, 9)) + chunk(b"IEND", b""))


left_path, right_path, out = sys.argv[1:4]
x0, y0, x1, y1 = (int(value) for value in sys.argv[4:8])
split = float(sys.argv[8]) if len(sys.argv) > 8 else 0.5
left, right = read_png(left_path), read_png(right_path)
middle = x0 + int((x1 - x0) * split)
line = bytes([110, 110, 110])
rows = []
for y in range(y0, y1):
    row = bytearray()
    for x in range(x0, x1):
        source = left if x < middle else right
        row += line if middle - 1 <= x <= middle else source[y][x * 3 : x * 3 + 3]
    rows.append(bytes(row))
write_png(out, rows)
