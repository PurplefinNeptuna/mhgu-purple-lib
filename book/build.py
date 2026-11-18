#!/usr/bin/env python3
"""Build the Purple-lib book and its shareable ZIP.

Cuts the snippets that the "Used in mods" pages include out of the mods' sources, by the line that
starts each item, so they follow the code without markers in it. Then runs `mdbook build`.
`--output DEST` also zips the HTML as DEST/purple-lib-book-rN.zip, rN being Purple-lib's version
(not under build/, where the distribution check accepts only mods' release and candidate ZIPs).
"""
import argparse
import json
import pathlib
import subprocess
import sys
import zipfile

BOOK = pathlib.Path(__file__).resolve().parent
MODS = BOOK.parent.parent
OUT = MODS.parent / 'build' / 'purple-lib-book'

# Snippet file -> (source under mods/, the lines that start each item it holds, in order).
SNIPPETS = {
    'pdb-register.rs': ('please-do-better/src/lib.rs', ['pub unsafe extern "C" fn purplelib_on_register']),
    'pdb-records.rs': ('please-do-better/src/purple_lib.rs', ['static OPTIONS:', 'const fn topic(', 'static HELP:']),
    'pdb-row.rs': ('please-do-better/src/purple_lib.rs', ['extern "C" fn row(']),
    'pdb-values.rs': ('please-do-better/src/purple_lib.rs', ['extern "C" fn get(', 'extern "C" fn set(', 'extern "C" fn closed(']),
    'pdb-help.rs': ('please-do-better/src/purple_lib.rs', ['extern "C" fn help_title(', 'extern "C" fn help_page(']),
    'pdb-add.rs': ('please-do-better/src/purple_lib.rs', ['pub fn register(']),
    'dn-add.rs': ('damage-numbers/src/purple_lib.rs', ['pub unsafe fn register(']),
    'dn-shown.rs': ('damage-numbers/src/purple_lib.rs', ['pub fn shown(']),
    'dn-value-text.rs': ('damage-numbers/src/purple_lib.rs', ['extern "C" fn value_text(']),
    'dn-action.rs': ('damage-numbers/src/purple_lib.rs', ['extern "C" fn action(']),
    'plt-row.rs': ('purple-lib-tester/core/src/rows.rs', ['pub extern "C" fn second_row(']),
    'plt-action.rs': ('purple-lib-tester/core/src/rows.rs', ['pub extern "C" fn second_action(']),
    'plt-window.rs': ('purple-lib-tester/src/lib.rs', ['pub extern "C" fn forge_onImGuiFreeRender(']),
    'plt-preview.rs': ('purple-lib-tester/src/lib.rs', ['fn preview<']),
}


def item(lines, start, source):
    """The item whose first code line starts with `start`, with the comments and attributes above it."""
    found = [i for i, line in enumerate(lines) if line.startswith(start)]
    if len(found) != 1:
        sys.exit(f'{source}: {len(found)} lines start with {start!r}; update SNIPPETS in {__file__}')
    first = last = found[0]
    while first > 0 and lines[first - 1].lstrip().startswith(('///', '//', '#[')):
        first -= 1
    # One-line items end on their own line; the rest at the first closing line in column 0.
    if not (lines[last].rstrip().endswith(';') and '{' not in lines[last]):
        last = next((j for j in range(last + 1, len(lines)) if lines[j][:1] in ('}', ')', ']')), None)
        if last is None:
            sys.exit(f'{source}: no end for {start!r}')
    return '\n'.join(lines[first:last + 1])


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--output', type=pathlib.Path, help='folder for the shareable ZIP')
    args = parser.parse_args()
    snippets = BOOK / 'src' / 'snippets'
    snippets.mkdir(exist_ok=True)
    for name, (source, starts) in SNIPPETS.items():
        lines = (MODS / source).read_text().split('\n')
        (snippets / name).write_text('\n\n'.join(item(lines, s, source) for s in starts) + '\n')
    subprocess.run(['mdbook', 'build', str(BOOK)], check=True)
    print(f'Book: {OUT / "index.html"}')
    if args.output is None:
        return
    args.output.mkdir(parents=True, exist_ok=True)
    version = json.loads((MODS / 'purple-lib' / 'DISTRIBUTION.json').read_text())['version']
    archive = args.output / f'purple-lib-book-{version}.zip'
    with zipfile.ZipFile(archive, 'w', zipfile.ZIP_DEFLATED) as z:
        for path in sorted(OUT.rglob('*')):
            if path.is_file():
                z.write(path, pathlib.Path('purple-lib-book') / path.relative_to(OUT))
    print(f'Archive: {archive}')


if __name__ == '__main__':
    main()
