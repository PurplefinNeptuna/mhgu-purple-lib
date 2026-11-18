#!/usr/bin/env python3
"""Check and build the Purple-lib book; --output DEST also zips it for sharing.

Before building, every C example in the book is compiled as C11 and as C++20 against the real
examples/cpp/purplelib.h, and every struct the book copies is compared with the header's. After
building, every local link and #anchor in the HTML must resolve.

A code block can name what it relies on in an HTML comment on the line before its fence:
  <!-- check: uses g_api OPTIONS -->   declares those names first (see CONTEXT)
  <!-- check: in-row -->              the block is the body of a `row` callback (`out` exists)

The ZIP is DEST/purple-lib-book-rN.zip, rN being Purple-lib's version. DEST must not be under
build/, where the distribution check accepts only mods' release and candidate ZIPs.
"""
import argparse
import json
import pathlib
import re
import subprocess
import sys
import zipfile

BOOK = pathlib.Path(__file__).resolve().parent
MOD = BOOK.parent
HEADER = MOD / 'examples' / 'cpp' / 'purplelib.h'
OUT = MOD.parent.parent / 'build' / 'purple-lib-book'

# Declarations a block may ask for with `uses`.
CONTEXT = {
    'g_api': 'static const PurpleLibApi *g_api;',
    'g_settings': 'static volatile uint32_t g_settings[2];',
    'g_window_open': 'static volatile bool g_window_open;',
    'OPTIONS': 'extern const PurpleLibOptions OPTIONS;',
    'HELP': 'extern const PurpleLibHelp HELP;',
    'PAGE_HELP': 'extern const PurpleLibHelp PAGE_HELP;',
    'title': 'const char *title(void *context, uint32_t language);',
    'row': 'bool row(void *context, uint32_t language, uint32_t index, PurpleLibOptionRow *out);',
    'get': 'uint32_t get(void *context, uint32_t index);',
    'set': 'void set(void *context, uint32_t index, uint32_t value);',
    'closed': 'void closed(void *context);',
}
COMPILERS = [
    ['gcc', '-std=c11', '-x', 'c'],
    ['g++', '-std=c++20', '-x', 'c++'],
]
WARNINGS = ['-Wall', '-Wextra', '-Werror', '-Wno-unused-parameter', '-Wno-unused-function',
            '-Wno-unused-variable', '-Wno-unused-but-set-variable']
BLOCK = re.compile(r'(?:<!-- check: (?P<check>[^>]*) -->\n)?```(?P<lang>\w*)\n(?P<code>.*?)```', re.S)
STRUCT = re.compile(r'typedef struct \{(.*?)\}\s*(\w+);', re.S)


def fields(text):
    """A struct's fields as normalised declarations, comments removed."""
    text = re.sub(r'/\*.*?\*/', '', text, flags=re.S)
    text = re.sub(r'//[^\n]*', '', text)
    return [' '.join(d.split()) for d in text.split(';') if d.strip()]


def check_examples():
    header_structs = {name: fields(body) for body, name in STRUCT.findall(HEADER.read_text())}
    failures = 0
    count = 0
    for page in sorted((BOOK / 'src').rglob('*.md')):
        for block in BLOCK.finditer(page.read_text()):
            code, check = block['code'], (block['check'] or '').split()
            if block['lang'] != 'c' or '{{#include' in code:
                continue
            count += 1
            where = f'{page.relative_to(BOOK)}:{block.start()}'
            struct = STRUCT.search(code)
            if struct:
                if header_structs.get(struct[2]) != fields(struct[1]):
                    print(f'{where}: {struct[2]} differs from purplelib.h')
                    failures += 1
                continue
            uses = check[1:] if check[:1] == ['uses'] else []
            unknown = [u for u in uses if u not in CONTEXT]
            if unknown or (check and check[0] not in ('uses', 'in-row')):
                sys.exit(f'{where}: unknown check {check}')
            body = code
            if check[:1] == ['in-row']:
                body = f'bool row_body(PurpleLibOptionRow *out) {{\n{code}return true;\n}}\n'
            unit = '#include <stddef.h>\n#include "purplelib.h"\n' + '\n'.join(CONTEXT[u] for u in uses) + '\n' + body
            for compiler in COMPILERS:
                result = subprocess.run([*compiler, *WARNINGS, '-fsyntax-only', '-I', str(HEADER.parent), '-'],
                                        input=unit, text=True, capture_output=True)
                if result.returncode != 0:
                    print(f'{where}: {compiler[0]} failed\n{result.stderr}')
                    failures += 1
    if failures:
        sys.exit(f'{failures} of {count} C examples failed')
    print(f'C examples: {count} checked with gcc and g++')


def check_links():
    pages = {p: p.read_text() for p in OUT.rglob('*.html')}
    ids = {p: set(re.findall(r'id="([^"]+)"', text)) for p, text in pages.items()}
    broken = []
    for page, text in pages.items():
        # 404.html is written for a server root; print.html repeats every page's links.
        if page.name in ('404.html', 'print.html'):
            continue
        for link in re.findall(r'href="([^"?]+)"', text):
            if '://' in link or link.startswith('mailto:'):
                continue
            path, _, anchor = link.partition('#')
            target = (page.parent / path).resolve() if path else page
            if not target.exists():
                broken.append(f'{page.relative_to(OUT)}: {link}')
            elif anchor and target.suffix == '.html' and anchor not in ids.get(target, set()):
                broken.append(f'{page.relative_to(OUT)}: {link} (no such anchor)')
    if broken:
        sys.exit('Broken links:\n' + '\n'.join(broken))
    print(f'Links: every local link in {len(pages) - 2} pages resolves')


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--output', type=pathlib.Path, help='folder for the shareable ZIP')
    args = parser.parse_args()
    check_examples()
    subprocess.run(['mdbook', 'build', str(BOOK)], check=True)
    check_links()
    print(f'Book: {OUT / "index.html"}')
    if args.output is None:
        return
    args.output.mkdir(parents=True, exist_ok=True)
    version = json.loads((MOD / 'DISTRIBUTION.json').read_text())['version']
    archive = args.output / f'purple-lib-book-{version}.zip'
    with zipfile.ZipFile(archive, 'w', zipfile.ZIP_DEFLATED) as z:
        for path in sorted(OUT.rglob('*')):
            if path.is_file():
                z.write(path, pathlib.Path('purple-lib-book') / path.relative_to(OUT))
    print(f'Archive: {archive}')


if __name__ == '__main__':
    main()
