"""Checks that the documents show the examples and their output exactly as the files have them."""
import pathlib

shown = {
    'README.md': ('examples/hello/src/main.rt', 'examples/hello/expected.txt'),
    'docs/api.md': ('examples/prove/src/main.rt', 'examples/prove/expected.txt', 'examples/framed/proofs/Lib.antt'),
    'docs/verification.md': ('examples/framed/src/main.rt', 'examples/framed/proofs/Lib.antt', 'examples/framed/expected.txt'),
}
for document, names in shown.items():
    text = pathlib.Path(document).read_text()
    missing = [name for name in names if f'\n{pathlib.Path(name).read_text()}```\n' not in text]
    if missing:
        raise SystemExit(f'{document} does not show {", ".join(missing)} as it is')
print('README.md, docs/api.md and docs/verification.md show the examples and their output as they are')
