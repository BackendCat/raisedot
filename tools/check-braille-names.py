"""Checks that Unicode's names of the 256 Braille patterns agree with the dot order the tests use.

The name of U+2800 + n lists the dots that are raised ("BRAILLE PATTERN DOTS-137"), and bit `k` of `n` is dot `k + 1`.
Needs only Python's own Unicode names, so no data file is kept in the repository.
"""
import unicodedata

if not __debug__:
    raise SystemExit("This check needs Python assertions. Remove -O and unset PYTHONOPTIMIZE.")

for pattern in range(256):
    name = unicodedata.name(chr(0x2800 + pattern))
    prefix = 'BRAILLE PATTERN DOTS-'
    dots = {int(digit) for digit in name[len(prefix):]} if name.startswith(prefix) else set()
    assert name == 'BRAILLE PATTERN BLANK' or name.startswith(prefix), name
    raised = {bit + 1 for bit in range(8) if pattern >> bit & 1}
    assert dots == raised, (pattern, name)
print('all 256 names agree')
