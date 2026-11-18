#!/usr/bin/env python3
"""Check and build the Purple-lib book into book/html/, which the release's API archive packs.

Before building, every C example in the book is compiled as C11 and as C++20 against the real
examples/cpp/purplelib.h, and every struct the book copies is compared with the header's. After
building, every local link and #anchor in the HTML must resolve.

A code block can name what it relies on in an HTML comment on the line before its fence:
  <!-- check: uses g_api OPTIONS -->   declares those names first (see CONTEXT)
  <!-- check: in-row -->              the block is the body of a `row` callback (`out` exists)

The API archive in DISTRIBUTION.json `archives` must list exactly the built book (under
purple-lib-book/), the example sources (under examples/) and the license texts of what mdBook puts
in the book (under licenses/). The build fails when it doesn't; --sync rewrites that entry.
"""
import argparse
import json
import pathlib
import re
import subprocess
import sys

BOOK = pathlib.Path(__file__).resolve().parent
MOD = BOOK.parent
HEADER = MOD / 'examples' / 'cpp' / 'purplelib.h'
OUT = BOOK / 'html'
DISTRIBUTION = MOD / 'DISTRIBUTION.json'
# Licenses of the third-party files mdBook writes into the book. The two font licenses ship inside
# the book itself (fonts/).
LICENSES = ['MDBOOK-MPL-2.0.txt', 'HIGHLIGHT-JS-BSD-3.txt', 'ELASTICLUNR-MIT.txt', 'MARK-JS-MIT.txt',
            'CLIPBOARD-JS-MIT.txt', 'FONT-AWESOME-FREE.txt']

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


def archive_entries():
    """The API archive's files, path in the ZIP -> source path from the workspace root."""
    root = MOD.parent.parent
    entries = {f'purple-lib-book/{p.relative_to(OUT)}': str(p.relative_to(root))
               for p in sorted(OUT.rglob('*')) if p.is_file()}
    entries.update({f'examples/{p.relative_to(MOD / "examples")}': str(p.relative_to(root))
                    for p in sorted((MOD / 'examples').rglob('*')) if p.is_file()})
    entries.update({f'licenses/{name}': str((MOD / 'licenses' / name).relative_to(root)) for name in LICENSES})
    return entries


def check_archive(sync):
    spec = json.loads(DISTRIBUTION.read_text())
    name = f'purple-lib-api-{spec["version"]}.zip'
    expected = archive_entries()
    if spec.get('archives', {}).get(name) == expected:
        print(f'Archive: {name} lists the {len(expected)} files')
        return
    if not sync:
        sys.exit(f'DISTRIBUTION.json archives.{name} differs from the built book; run with --sync')
    spec['archives'] = {name: expected}
    DISTRIBUTION.write_text(json.dumps(spec, indent=2, ensure_ascii=False) + '\n')
    print(f'Archive: {name} rewritten with {len(expected)} files')


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--sync', action='store_true', help='rewrite the API archive entry in DISTRIBUTION.json')
    args = parser.parse_args()
    check_examples()
    # mdBook logs a missing include as an error and still writes the book.
    result = subprocess.run(['mdbook', 'build', str(BOOK)], text=True, capture_output=True)
    if result.returncode != 0 or 'ERROR' in result.stderr:
        sys.exit(result.stderr)
    check_links()
    print(f'Book: {OUT / "index.html"}')
    check_archive(args.sync)


if __name__ == '__main__':
    main()
