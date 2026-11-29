"""Xvfb's screen (the XWD file its -fbdir keeps) as a PNG, for scripts/drive.sh.

    python3 -I scripts/xwd-to-png.py <Xvfb_screen0> <out.png> [x y width height | window]

`window` keeps just the window: the screen around it is pure black, which no theme's background is
(the window's place isn't fixed: GPUI centres it, two pixels off).

Plain Python, no modules to install: XWD is a header and rows of pixels, and a PNG is those rows
compressed with zlib.
"""
import struct
import sys
import zlib


def window(data, start, bytes_per_line, width, height):
    """Where the window is: what isn't black along the screen's middle row and middle column."""

    def is_black(x, y):
        offset = start + y * bytes_per_line + x * 4
        return data[offset : offset + 3] == b"\x00\x00\x00"

    columns = [x for x in range(width) if not is_black(x, height // 2)]
    rows = [y for y in range(height) if not is_black(width // 2, y)]
    if not columns or not rows:
        sys.exit("no window on the screen")
    return columns[0], rows[0], columns[-1] - columns[0] + 1, rows[-1] - rows[0] + 1


def main():
    source, target = sys.argv[1], sys.argv[2]
    data = open(source, "rb").read()
    fields = struct.unpack(">25I", data[:100])
    header_size, width, height = fields[0], fields[4], fields[5]
    byte_order, bits_per_pixel, bytes_per_line, ncolors = fields[7], fields[11], fields[12], fields[19]
    if bits_per_pixel != 32:
        sys.exit(f"expected 32 bits a pixel, got {bits_per_pixel}")
    start = header_size + ncolors * 12
    if len(sys.argv) >= 7:
        x, y, w, h = (int(v) for v in sys.argv[3:7])
    elif sys.argv[3:4] == ["window"]:
        x, y, w, h = window(data, start, bytes_per_line, width, height)
    else:
        x, y, w, h = 0, 0, width, height
    rows = []
    for row in range(y, y + h):
        line = data[start + row * bytes_per_line + x * 4 : start + row * bytes_per_line + (x + w) * 4]
        out = bytearray(w * 3)
        # Least significant byte first: blue, green, red, unused.
        if byte_order == 0:
            out[0::3], out[1::3], out[2::3] = line[2::4], line[1::4], line[0::4]
        else:
            out[0::3], out[1::3], out[2::3] = line[1::4], line[2::4], line[3::4]
        rows.append(b"\x00" + bytes(out))

    def chunk(kind, body):
        return struct.pack(">I", len(body)) + kind + body + struct.pack(">I", zlib.crc32(kind + body))

    png = b"\x89PNG\r\n\x1a\n"
    png += chunk(b"IHDR", struct.pack(">IIBBBBB", w, h, 8, 2, 0, 0, 0))
    png += chunk(b"IDAT", zlib.compress(b"".join(rows), 6))
    png += chunk(b"IEND", b"")
    open(target, "wb").write(png)


main()
