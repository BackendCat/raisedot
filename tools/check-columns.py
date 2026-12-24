"""Checks the table of characters that take one column, in src/columns.rt, against Unicode's own data.

Every character in it has to be assigned, no control character and no mark that joins another one, and neither wide nor
full width. Those that Unicode calls ambiguous pass: a terminal shows them in one column unless it is set to show them in
two, which some do for East Asian text. Needs only the data of Python's `unicodedata`, so none is kept in the repository.
"""
import pathlib
import re
import unicodedata

table = pathlib.Path('src/columns.rt').read_text().split('match symbol as u32 {')[1].split('_ => false')[0]
table = re.sub(r'//.*', '', table)
symbols = [
    chr(code)
    for first, last in re.findall(r'(0x[0-9a-f]+)(?:\.\.=(0x[0-9a-f]+))?', table)
    for code in range(int(first, 16), int(last or first, 16) + 1)
]
for symbol in symbols:
    category, width = unicodedata.category(symbol), unicodedata.east_asian_width(symbol)
    assert category[0] not in 'CM' and width not in ('W', 'F'), (hex(ord(symbol)), category, width)
assert len(symbols) > 900, 'the table was not found'
print(f'{len(symbols)} characters take one column, by Unicode {unicodedata.unidata_version}')
