"""Draws docs/evening.svg, the picture in the README, from what examples/evening prints.

    draw-example.py            writes it
    draw-example.py --check    says whether it is up to date
"""
import pathlib
import re
import sys

COLUMN, ROW = 10, 20
OWN_INK, OWN_PAPER = '#f4efe3', '#10161f'
# Where the dot of each bit of a Braille character stands.
PLACES = [(0, 0), (0, 1), (0, 2), (1, 0), (1, 1), (1, 2), (0, 3), (1, 3)]
# The part of a cell that a block character fills: left, top, right and bottom in halves and eighths.
BLOCKS = {
    '\u2580': (0, 0, 2, 4), '\u2584': (0, 4, 2, 8), '\u258c': (0, 0, 1, 8), '\u2582': (0, 6, 2, 8), '\u2586': (0, 2, 2, 8),
    '\u2598': (0, 0, 1, 4), '\u259d': (1, 0, 2, 4), '\u2596': (0, 4, 1, 8), '\u2597': (1, 4, 2, 8),
}


def cells(text):
    """Each cell as (column, row, character, ink, paper)."""
    for row, line in enumerate(text.splitlines()):
        column, ink, paper = 0, OWN_INK, OWN_PAPER
        for sequence, symbol in re.findall(r'\x1b\[([\d;]*)m|(.)', line):
            if symbol:
                yield column, row, symbol, ink, paper
                column += 1
                continue
            colour = '#%02x%02x%02x' % tuple(map(int, sequence.split(';')[2:])) if ';2;' in sequence else None
            if sequence.startswith('38') or sequence in ('39', '0'):
                ink = colour or OWN_INK
            if sequence.startswith('48') or sequence in ('49', '0'):
                paper = colour or OWN_PAPER


def svg(text):
    drawn = list(cells(text))
    width, height = COLUMN * (1 + max(cell[0] for cell in drawn)), ROW * (1 + max(cell[1] for cell in drawn))
    parts = [
        f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {width} {height}" width="{width}" height="{height}" role="img" aria-labelledby="t">',
        '<title id="t">A sailing boat of dots on a sea at sunset, in blocks of colour, and a line of text</title>',
        '<g shape-rendering="crispEdges">',
    ]
    front = []
    for column, row, symbol, ink, paper in drawn:
        x, y = column * COLUMN, row * ROW
        parts.append(f'<path d="M{x} {y}h{COLUMN}v{ROW}h-{COLUMN}z" fill="{paper}"/>')
        if symbol in BLOCKS:
            left, top, right, bottom = BLOCKS[symbol]
            wide, high = (right - left) * COLUMN // 2, (bottom - top) * ROW // 8
            parts.append(f'<path d="M{x + left * COLUMN // 2} {y + top * ROW // 8}h{wide}v{high}h-{wide}z" fill="{ink}"/>')
        elif 0x2800 <= ord(symbol) <= 0x28ff:
            for bit, (across, down) in enumerate(PLACES):
                if ord(symbol) >> bit & 1:
                    front.append(f'<circle cx="{x + 2.5 + 5 * across}" cy="{y + 2.5 + 5 * down}" r="1.9" fill="{ink}"/>')
        elif symbol != ' ':
            front.append(f'<text x="{x + 5}" y="{y + 15}" text-anchor="middle" font-family="monospace" font-size="16" fill="{ink}">{symbol}</text>')
    return '\n'.join(parts + ['</g>'] + front) + '\n</svg>\n'


picture, drawn = pathlib.Path('docs/evening.svg'), svg(pathlib.Path('examples/evening/expected.txt').read_text())
if sys.argv[1:] != ['--check']:
    picture.write_text(drawn)
elif picture.read_text() != drawn:
    raise SystemExit('docs/evening.svg is not what examples/evening prints; run tools/draw-example.py')
