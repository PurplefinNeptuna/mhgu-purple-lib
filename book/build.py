#!/usr/bin/env python3
"""Build the Purple-lib book with mdbook; --output DEST also zips it for sharing.

The ZIP is DEST/purple-lib-book-rN.zip, rN being Purple-lib's version. DEST must not be under
build/, where the distribution check accepts only mods' release and candidate ZIPs.
"""
import argparse
import json
import pathlib
import subprocess
import zipfile

BOOK = pathlib.Path(__file__).resolve().parent
OUT = BOOK.parent.parent.parent / 'build' / 'purple-lib-book'


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--output', type=pathlib.Path, help='folder for the shareable ZIP')
    args = parser.parse_args()
    subprocess.run(['mdbook', 'build', str(BOOK)], check=True)
    print(f'Book: {OUT / "index.html"}')
    if args.output is None:
        return
    args.output.mkdir(parents=True, exist_ok=True)
    version = json.loads((BOOK.parent / 'DISTRIBUTION.json').read_text())['version']
    archive = args.output / f'purple-lib-book-{version}.zip'
    with zipfile.ZipFile(archive, 'w', zipfile.ZIP_DEFLATED) as z:
        for path in sorted(OUT.rglob('*')):
            if path.is_file():
                z.write(path, pathlib.Path('purple-lib-book') / path.relative_to(OUT))
    print(f'Archive: {archive}')


if __name__ == '__main__':
    main()
