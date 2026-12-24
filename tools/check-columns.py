"""Checks the table of characters that take one column, in src/columns.rt, against Unicode's own data.

Every character in it has to be assigned, no control character and no mark that joins another one, and neither wide nor
full width. Those that Unicode calls ambiguous pass and are counted: a terminal shows them in one column unless it is set to
show them in two, which some are for East Asian text. Needs only the data of Python's `unicodedata`, so none is kept in the repository.
"""
import pathlib
import re
import unicodedata

table = pathlib.Path('src/columns.rt').read_text().split('match symbol as u32 {')[1].split('_ => false')[0]
table = re.sub(r'//.*', '', table)
PATTERN = r'(0x[0-9a-f]+)(?:\.\.=(0x[0-9a-f]+))?'
# A character written another way, such as 'a' or 97, would go unseen.
unread = re.sub(rf'{PATTERN}|=> true,|[|\s]', '', table)
assert not unread, f'in the table, but not understood: {unread}'
symbols = [
    chr(code)
    for first, last in re.findall(PATTERN, table)
    for code in range(int(first, 16), int(last or first, 16) + 1)
]
for symbol in symbols:
    category, width = unicodedata.category(symbol), unicodedata.east_asian_width(symbol)
    assert category[0] not in 'CM' and width not in ('W', 'F'), (hex(ord(symbol)), category, width)
assert len(symbols) > 900, 'the table was not found'
ambiguous = sum(unicodedata.east_asian_width(symbol) == 'A' for symbol in symbols)
print(f'{len(symbols)} characters take one column, but {ambiguous} of them two where East Asian widths are set; '
      f'by Unicode {unicodedata.unidata_version}')
