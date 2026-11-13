#!/usr/bin/env python3
"""Check the staged candidate: native imports, exact code signatures, the flag-rule audit and the
payload inventory. Static analysis only; it proves nothing about gameplay, which needs a user run."""
import ast,json,re,subprocess
from pathlib import Path
from paths import MOD,CONFIG,BUILD_ROOT,CARGO_TARGET,VERSION,input_path
from build import doctor,digest,record,source_hashes
from mhgu_binary import Nro,main_image
from native_support import nso_exports

NRO='purple_lib.nro'
# Hook targets, mirrored from core/src/lib.rs (hook-index order).
HOOKS=[0x792490,0x6786d0,0x7918d8,0x6793d0,0x66fd7c,0x674da0,0x674e7c,0x5ab7c0,0x5ababc,0x5aa968,0xbaade4]
# GE stays untouched: no SEL/MRS/MSR or parallel add/subtract in emitted code.
GE_AFFECTING=re.compile(r'\t(?:sel|mrs|msr|[su]h?(?:add|sub)(?:8|16)|[su]h?(?:asx|sax)|q(?:add|sub)(?:8|16))\b',re.I)
def verify():
    doctor();path=BUILD_ROOT/('package/romfs/nativeNX/plugins/'+NRO)
    data=path.read_bytes();nro=Nro(data)
    elf=CARGO_TARGET/'armv7a-none-eabi/release/libpurple_lib.so'
    # DT_TEXTREL / DF_TEXTREL require writes to memory the Switch maps read-only.
    if 22 in nro.tags or nro.tags.get(30,0)&4:
        raise ValueError('NRO requires dynamic relocations in read-only memory')
    receipt=json.loads((BUILD_ROOT/'build.json').read_text())
    if receipt.get('version')!=VERSION or receipt['nro_sha256']!=digest(path) or receipt.get('source_sha256')!=source_hashes():
        raise ValueError('Build receipt differs from the staged NRO or current sources')
    exports={n.decode() for n,e,*_ in nro.symbols if n and e[5] and e[3]>>4==1}
    if exports!={'forge_onLoad','forge_onInit','forge_onUpdate','purplelib_api_version','purplelib_add_options','purplelib_add_help','purplelib_hold_input','purplelib_options_shown','purplelib_options_row','purplelib_add_set_help','init','fini'}:
        raise ValueError('Unexpected plugin exports: '+str(exports))
    imports={n.decode() for n,e,*_ in nro.symbols if n and not e[5] and e[3]>>4==1}
    available=set().union(*(nso_exports(input_path(n)) for n in ['main','sdk','forge']))
    if imports-available: raise ValueError('Unresolved native imports: '+str(imports-available))
    # Every window the plugin checks must match the pinned NSO, or install refuses in game.
    image,_=main_image(input_path('main').read_bytes())
    source=(MOD/'core/src/signatures.rs').read_text();windows=[]
    for offset,raw in re.findall(r'\(0x([0-9a-f]+), \[([^\]]+)\]\)',source):
        expected=bytes(ast.literal_eval('['+raw+']'));offset=int(offset,16)
        if len(expected)!=64 or image[offset:offset+64]!=expected: raise ValueError('Signature mismatch: '+hex(offset))
        windows.append(offset)
    if len(windows)!=34 or windows[:len(HOOKS)]!=HOOKS or windows[-1]!=0x172e52c: raise ValueError('Signature table changed')
    # Every vtable word the plugin relies on, read from the pinned main (relocated words hold
    # main-relative offsets in the image).
    lib=(MOD/'core/src/lib.rs').read_text()
    const=lambda name:int(re.search(r'pub const '+name+r': u32 = (0x[0-9a-f]+);',lib)[1],16)
    word=lambda a:int.from_bytes(image[a:a+4],'little')
    forgame=re.search(r'pub const FORGAME_SLOTS[^=]*=\s*\[(.*?)\];',lib,re.S)[1]
    slots=[(int(a,16),int(b,16)) for a,b in re.findall(r'\((0x[0-9a-f]+), (0x[0-9a-f]+)\)',forgame)]
    menus=re.search(r'pub const MENU_SLOTS[^=]*=\s*\[(.*?)\];',lib,re.S)[1]
    menu_slots=[(const(v),int(a,16),int(b,16)) for v,a,b in re.findall(r'\((\w+), (0x[0-9a-f]+), (0x[0-9a-f]+)\)',menus)]
    if len(slots)!=6 or len(menu_slots)!=4: raise ValueError('Vtable slot tables changed')
    for table,slot,target in [(const('FORGAME_VTABLE'),a,b) for a,b in slots]+menu_slots:
        if word(table+slot)!=target: raise ValueError(f'Vtable {table:#x} slot {slot:#x} holds {word(table+slot):#x}, not {target:#x}')
    disasm=subprocess.check_output([Path(CONFIG['devkitarm'])/'bin/arm-none-eabi-objdump','-d',elf],text=True)
    writes=[line for line in disasm.splitlines() if GE_AFFECTING.search(line)]
    if writes: raise ValueError('GE-affecting instruction emitted: '+str(writes[:5]))
    # The C++ example builds for the Switch with the workspace's C++ plugin template flags and imports
    # nothing but the linker-provided GOT symbol.
    gxx=Path(CONFIG['devkitarm'])/'bin/arm-none-eabi-g++';example=CARGO_TARGET/'example.o'
    subprocess.run([gxx,'-std=c++17','-Wall','-Wextra','-Werror','-O2','-fPIC','-marm','-march=armv8-a+crc+crypto',
        '-mfloat-abi=softfp','-mfpu=crypto-neon-fp-armv8','-fno-exceptions','-fno-rtti','-fno-unwind-tables',
        '-fno-asynchronous-unwind-tables','-fno-threadsafe-statics','-fno-builtin','-fno-tree-loop-distribute-patterns',
        '-c',MOD/'examples/cpp/example.cpp','-o',example],check=True)
    undefined=set(subprocess.check_output([Path(CONFIG['devkitarm'])/'bin/arm-none-eabi-nm','-u',example],text=True).split())-{'U','_GLOBAL_OFFSET_TABLE_'}
    if undefined: raise ValueError('C++ example imports '+str(undefined))
    expected={'romfs/nativeNX/plugins/'+NRO,'manifest.txt'}
    package=BUILD_ROOT/'package';actual={str(p.relative_to(package)) for p in package.rglob('*') if p.is_file()}
    if actual!=expected: raise ValueError('Unexpected runtime payload files: '+str(actual))
    record('verify.json',{'status':'PASSED','nro_sha256':digest(path),'elf_sha256':digest(elf),
        'exports':sorted(exports),'strong_imports':sorted(imports),'signature_windows':[hex(w) for w in windows],
        'hook_addresses':[hex(h) for h in HOOKS],'hook_abi_bytes':24,'ordinary_hook_slot_bytes':16,'text_relocations':False,
        'ge_affecting_instructions':0,'runtime_test':'NOT RUN'})
    print('PASS: native imports, C++ example, 34 game windows, 10 vtable slots, GE audit, exports and payload inventory')
if __name__=='__main__': verify()
