"""Checks the characters that src/columns.rt takes for one column wide against Unicode's own data: the table of `one_column`, and what
`takes_one_column` adds to it.

Every one has to be assigned, no control character and no mark that joins another one, and neither wide nor full width. Those that
Unicode calls ambiguous pass and are counted: a terminal shows them in one column unless it is set to show them in two, which some
are for East Asian text. Needs only the data of Python's `unicodedata`, so none is kept in the repository.
"""
import pathlib
import re
import unicodedata

if not __debug__:
    raise SystemExit("This check needs Python assertions. Remove -O and unset PYTHONOPTIMIZE.")

PATTERN = r'(0x[0-9a-f]+)(?:\.\.=(0x[0-9a-f]+))?'
code = re.sub(r'//.*', '', pathlib.Path('src/columns.rt').read_text())


def symbols_between(start, end):
    ranges = code.split(start)[1].split(end)[0]
    # A character written another way, such as 'a' or 97, would go unseen.
    unread = re.sub(rf'{PATTERN}|=> true,|[|\s]', '', ranges)
    assert not unread, f'in the table, but not understood: {unread}'
    return [
        chr(number)
        for first, last in re.findall(PATTERN, ranges)
        for number in range(int(first, 16), int(last or first, 16) + 1)
    ]


for name, start, end, least in [
    ('one_column', 'match symbol as u32 {', '_ => false', 900),
    ('takes_one_column', 'symbol as u32,', ')', 700),
]:
    symbols = symbols_between(start, end)
    for symbol in symbols:
        category, width = unicodedata.category(symbol), unicodedata.east_asian_width(symbol)
        assert category[0] not in 'CM' and width not in ('W', 'F'), (hex(ord(symbol)), category, width)
    assert len(symbols) > least, f'the ranges of {name} were not found'
    ambiguous = sum(unicodedata.east_asian_width(symbol) == 'A' for symbol in symbols)
    print(f'{name}: {len(symbols)} characters take one column, but {ambiguous} of them two where East Asian widths are set; '
          f'by Unicode {unicodedata.unidata_version}')
