"""Checks that the README shows the examples and their output exactly as the files have them."""
import pathlib

shown = ('examples/hello/src/main.rt', 'examples/hello/expected.txt',
         'examples/framed/src/main.rt', 'examples/framed/proofs/Lib.antt', 'examples/framed/expected.txt')
readme = pathlib.Path('README.md').read_text()
missing = [name for name in shown if f'\n{pathlib.Path(name).read_text()}```\n' not in readme]
if missing:
    raise SystemExit(f'README.md does not show {", ".join(missing)} as it is')
print('the README shows the examples and their output as they are')
