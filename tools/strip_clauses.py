"""Turns the crate's Rattle sources into plain Rust, so that rustc can run the code with the clauses taken out.

Usage: strip_clauses.py SRC_DIR OUT_DIR

Only what the sources use is handled: crate attributes, model impls, ghost fields and imports, one-line clauses, and
`fill_bytes`, which Rust spells `fill`. It checks nothing about Rattle itself.
"""
import pathlib
import re
import sys


def strip(text: str) -> str:
    text = re.sub(r'#!\[(targets\("[^"]*"\)|total)\]\n', '', text)
    # No Rust closure is `Drop`, and Rust needs no such bound to drop one.
    text = text.replace(' + Drop>', '>')
    text = text.replace('#[derive(Drop)]\n', '').replace('use std::marker::Model;\n', '')
    text = text.replace('use core::slice::fill_bytes;\n', '').replace('#[unconfined]\n', '')
    text = re.sub(r'fill_bytes\(&mut ([\w.]+), (\w+)\)', r'\1.fill(\2)', text)
    text = re.sub(r'impl Model for \w+ \{.*?\n\}\n', '', text, flags=re.S)
    text = re.sub(r'ghost \{[^\n]*\};\n', '', text)
    text = re.sub(r'\n    ghost \w+: \{[^\n]*', '', text)
    return re.sub(r'\n +(ensures|requires)( \w+)? \{[^\n]*\}(?=\n)', '', text)


source, target = map(pathlib.Path, sys.argv[1:3])
target.mkdir(parents=True, exist_ok=True)
for file in source.glob('*.rt'):
    (target / file.with_suffix('.rs').name).write_text(strip(file.read_text()))
