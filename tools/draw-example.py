"""Draws docs/example.svg, the picture in the README, from what examples/clock prints.

    draw-example.py            writes it
    draw-example.py --check    says whether it is up to date
"""
import pathlib
import re
import sys

COLUMN, ROW = 26, 52
DOT = COLUMN / 2
MARGIN = 26
PANEL, GRID, OWN_INK = '#10161f', '#1b2636', '#f4efe3'
# Where the dot of each bit of a Braille character stands.
PLACES = [(0, 0), (0, 1), (0, 2), (1, 0), (1, 1), (1, 2), (0, 3), (1, 3)]


def cells(text):
    """Each character that is seen, as (column, row, character, colour)."""
    for row, line in enumerate(text.splitlines()):
        column, ink = 0, OWN_INK
        for sequence, symbol in re.findall(r'\x1b\[([\d;]*)m|(.)', line):
            if symbol:
                if symbol not in ' \u2800':
                    yield column, row, symbol, ink
                column += 1
            elif sequence.startswith('38;2;'):
                ink = '#%02x%02x%02x' % tuple(map(int, sequence.split(';')[2:]))
            else:
                ink = OWN_INK


def svg(text):
    plain = re.sub(r'\x1b\[[\d;]*m', '', text).splitlines()
    columns, rows = max(map(len, plain)), len(plain)
    left, width, height = (640 - columns * COLUMN) // 2, 640, rows * ROW + 2 * MARGIN
    parts = [
        f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {width} {height}" width="{width}" height="{height}" role="img" aria-labelledby="t">',
        '<title id="t">A clock face drawn with Braille dots, with two hands and the digits 12 and 10:10 as text</title>',
        f'<rect width="{width}" height="{height}" rx="12" fill="{PANEL}"/>',
    ]
    lines = [f'M{left + i * COLUMN} {MARGIN}v{rows * ROW}' for i in range(columns + 1)]
    lines += [f'M{left} {MARGIN + i * ROW}h{columns * COLUMN}' for i in range(rows + 1)]
    parts.append(f'<path d="{"".join(lines)}" stroke="{GRID}" fill="none"/>')
    for column, row, symbol, ink in cells(text):
        x, y = left + column * COLUMN, MARGIN + row * ROW
        if 0x2800 <= ord(symbol) <= 0x28ff:
            for bit, (across, down) in enumerate(PLACES):
                if ord(symbol) >> bit & 1:
                    parts.append(f'<circle cx="{x + DOT * (across + 0.5)}" cy="{y + DOT * (down + 0.5)}" r="4.6" fill="{ink}"/>')
        else:
            parts.append(f'<text x="{x + COLUMN // 2}" y="{y + 37}" text-anchor="middle" font-family="monospace" font-size="32" fill="{ink}">{symbol}</text>')
    return '\n'.join(parts) + '\n</svg>\n'


picture, drawn = pathlib.Path('docs/example.svg'), svg(pathlib.Path('examples/clock/expected.txt').read_text())
if sys.argv[1:] != ['--check']:
    picture.write_text(drawn)
elif picture.read_text() != drawn:
    raise SystemExit('docs/example.svg is not what examples/clock prints; run tools/draw-example.py')
