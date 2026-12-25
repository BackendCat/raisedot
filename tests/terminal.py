"""Shows frames in a real terminal, tmux, and reads back what stands there: tests/terminal.py PROGRAM

PROGRAM is `tests/terminal/frames.rs`, which `tools/plain-rust.sh` builds. tmux runs with a server of its own, without anybody's settings.

- Random frames of changing sizes, in a window of just their size: after each text, every cell has the symbol and the colours of the frame.
- The same with symbols that are not one column wide: every cell is right but those and the ones beside them.
- A frame that was cut after any of its bytes, and then `LEAVE`: what was there before is back, with the cursor and without colours.
"""
import os
import pathlib
import re
import subprocess
import sys
import tempfile
import time

ENTER = b'\x1b[?1049h\x1b[?25l'
LEAVE = b'\x1b[?2026l\x1b[0m\x1b[?25h\x1b[?1049l'
PLAIN = ('-', '-')
folder = tempfile.TemporaryDirectory()
socket = pathlib.Path(folder.name, 'tmux')
pipe = pathlib.Path(folder.name, 'text')
environment = {name: value for name, value in os.environ.items() if not name.startswith('TMUX')}


def tmux(*words):
    done = subprocess.run(['tmux', '-S', socket, *words], env=environment, capture_output=True, check=True, timeout=10)
    return done.stdout.decode()


class Terminal:
    def __init__(self, columns, rows):
        os.mkfifo(pipe)
        tmux('-f', '/dev/null', 'new-session', '-d', '-x', str(columns), '-y', str(rows), f'stty raw -echo; exec cat {pipe}')
        tmux('set', '-g', 'status', 'off')
        self.resize(columns, rows)
        self.pipe = pipe.open('wb', buffering=0)
        self.count = 0

    def resize(self, columns, rows):
        tmux('resize-window', '-x', str(columns), '-y', str(rows))
        assert self.asked('#{pane_width} #{pane_height}') == f'{columns} {rows}'

    def asked(self, question):
        return tmux('display', '-p', question).rstrip('\n')

    def send(self, text):
        """Returns once tmux has read all of it: then the pane has the title that comes last."""
        self.count += 1
        self.pipe.write(text + b'\x1b]2;%d\x1b\\' % self.count)
        end = time.monotonic() + 10
        while self.asked('#{pane_title}') != str(self.count):
            assert time.monotonic() < end, 'tmux does not read on'

    def cells(self, columns, rows):
        """The symbol, ink and paper of each cell, row by row. Colours run on from one line to the next."""
        shown = []
        ink, paper = PLAIN
        for line in tmux('capture-pane', '-p', '-e', '-N').split('\n')[:rows]:
            row = []
            for codes, symbol in re.findall('\x1b\\[([0-9;]*)m|(.)', line):
                if symbol:
                    row.append((symbol, ink, paper))
                    continue
                codes = codes.split(';')
                while codes:
                    code = codes.pop(0)
                    if code in ('', '0'):
                        ink, paper = PLAIN
                    elif code == '39':
                        ink = '-'
                    elif code == '49':
                        paper = '-'
                    elif code in ('38', '48'):
                        assert codes.pop(0) == '2', line
                        colour, codes = '.'.join(codes[:3]), codes[3:]
                        ink, paper = (colour, paper) if code == '38' else (ink, colour)
                    else:
                        raise AssertionError(f'not a colour: {code} in {line!r}')
            shown.append(row)
        return shown


def frames(*words):
    for line in subprocess.run([sys.argv[1], *map(str, words)], capture_output=True, check=True, text=True).stdout.splitlines():
        columns, rows, text, *cells = line.split(' ')
        cells = [(chr(int(symbol, 16)), ink, paper) for symbol, ink, paper in (cell.split('/') for cell in cells)]
        columns = int(columns)
        yield columns, int(rows), bytes.fromhex(text.rstrip('.')), [cells[i:i + columns] for i in range(0, len(cells), columns)]


def bare(cell):
    """A space has no ink that anybody could see."""
    symbol, ink, paper = cell
    return (symbol, '-' if symbol == ' ' else ink, paper)


def check(terminal, seed, count):
    size = None
    terminal.send(b'\x1b[0m\x1b[2J')
    for number, (columns, rows, text, wanted) in enumerate(frames(seed, count)):
        if (columns, rows) != size:
            size = (columns, rows)
            terminal.resize(*size)
        terminal.send(text)
        shown = terminal.cells(*size)
        for row in range(rows):
            line = [bare(cell) for cell in shown[row]]
            line += [(' ', *PLAIN)] * (columns - len(line))
            assert line == wanted[row], f'seed {seed}, frame {number}, row {row}:\n{line}\n{wanted[row]}'


# What the frames program calls odd.
ODD = '\u6e56\U0001f680\u0301\u200b\u202e\ufeff\ufe0f\uff21'


def check_odd(terminal, seed, count):
    # Terminals don't agree on all of them.
    width = {}
    for symbol in ODD:
        terminal.send(b'\ra' + symbol.encode())
        width[symbol] = int(terminal.asked('#{cursor_x}')) - 1
    size = None
    terminal.send(b'\x1b[0m\x1b[2J')
    for number, (columns, rows, text, wanted) in enumerate(frames(seed, count, 'odd')):
        if (columns, rows) != size:
            size = (columns, rows)
            terminal.resize(*size)
        terminal.send(text)
        shown = terminal.cells(*size)
        for row in range(rows):
            line = []
            for symbol, ink, paper in shown[row]:
                line += [bare((symbol, ink, paper))] * width.get(symbol, 1)
            line += [(' ', *PLAIN)] * (columns - len(line))
            for column in range(columns):
                near = wanted[row][max(column - 1, 0):column + 2]
                if not any(symbol in ODD for symbol, _, _ in near):
                    assert line[column] == wanted[row][column], \
                        f'seed {seed}, frame {number}, row {row}, column {column}:\n{line}\n{wanted[row]}'


def check_cuts(terminal):
    terminal.resize(20, 5)
    terminal.send(b'\x1b[0m\x1b[2J\x1b[Hbefore\r\n$ ')
    before = terminal.cells(20, 5)
    text = next(frames(7, 1))[2]
    for end in range(len(text) + 1):
        terminal.send(ENTER + text[:end] + LEAVE + b'x')
        flags = terminal.asked('#{alternate_on} #{cursor_flag} #{cursor_x} #{cursor_y}')
        assert flags == '0 1 3 1', f'cut after {end} bytes: {flags}'
        shown = terminal.cells(20, 5)
        assert shown[1][:3] == [('$', *PLAIN), (' ', *PLAIN), ('x', *PLAIN)], f'cut after {end} bytes: {shown[1]}'
        assert (shown[0], shown[2:]) == (before[0], before[2:]), f'cut after {end} bytes: {shown}'
        terminal.send(b'\b\x1b[K')
    return len(text)


terminal = Terminal(20, 5)
try:
    for seed in range(1, 5):
        check(terminal, seed, 100)
    for seed in range(1, 5):
        check_odd(terminal, seed, 100)
    cuts = check_cuts(terminal)
finally:
    tmux('kill-server')
print(f'tmux shows 400 frames as they are, 400 with odd symbols but for those and their neighbours, and is as before after {cuts} cuts')
