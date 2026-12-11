#!/usr/bin/env python3
"""Check the staged candidate: native imports, exact code signatures, the flag-rule audit and the
payload inventory. Static analysis only; it proves nothing about gameplay, which needs a user run."""
import ast
import json
import re
import subprocess
from pathlib import Path
from paths import MOD,CONFIG,BUILD_ROOT,CARGO_TARGET,VERSION,input_path
from build import doctor,digest,record,source_hashes
from mhgu_binary import Nro,main_image
from native_support import nso_exports
from windows import WINDOWS

NRO='purple_lib.nro'
# Hook targets in hook-index order: the entries of scripts/windows.py that name an index constant.
HOOKS=[entry[0] for entry in WINDOWS if len(entry)==3]
# The plugin's exports: link/exported.txt, which the linker follows.
EXPORTS=set(re.search(r'global:(.*?)local:',(MOD/'link/exported.txt').read_text(),re.S)[1].replace(';',' ').split())
# GE stays untouched: no SEL/MRS/MSR or parallel add/subtract in emitted code.
GE_AFFECTING=re.compile(r'\t(?:sel|mrs|msr|[su]h?(?:add|sub)(?:8|16)|[su]h?(?:asx|sax)|q(?:add|sub)(?:8|16))\b',re.I)
def verify():
    doctor()
    path=BUILD_ROOT/('package/romfs/nativeNX/plugins/'+NRO)
    data=path.read_bytes()
    nro=Nro(data)
    elf=CARGO_TARGET/'armv7a-none-eabi/release/libpurple_lib.so'
    # DT_TEXTREL / DF_TEXTREL require writes to memory the Switch maps read-only.
    if 22 in nro.tags or nro.tags.get(30,0)&4:
        raise ValueError('NRO requires dynamic relocations in read-only memory')
    receipt=json.loads((BUILD_ROOT/'build.json').read_text())
    if (receipt.get('version')!=VERSION or receipt['nro_sha256']!=digest(path)
            or receipt.get('source_sha256')!=source_hashes()):
        raise ValueError('Build receipt differs from the staged NRO or current sources')
    exports={n.decode() for n,e,*_ in nro.symbols if n and e[5] and e[3]>>4==1}
    if exports!=EXPORTS or len(EXPORTS)!=13:
        raise ValueError('Plugin exports differ from link/exported.txt: '+str(exports^EXPORTS))
    imports={n.decode() for n,e,*_ in nro.symbols if n and not e[5] and e[3]>>4==1}
    available=set().union(*(nso_exports(input_path(n)) for n in ['main','sdk','forge']))
    if imports-available:
        raise ValueError('Unresolved native imports: '+str(imports-available))
    # Every window the plugin checks must match the pinned NSO, or install refuses in game.
    image,_=main_image(input_path('main').read_bytes())
    source=(MOD/'core/src/signatures.rs').read_text()
    windows=[]
    for offset,raw in re.findall(r'\(0x([0-9a-f]+), \[([^\]]+)\]\)',source):
        expected=bytes(ast.literal_eval('['+raw+']'))
        offset=int(offset,16)
        if len(expected)!=64 or image[offset:offset+64]!=expected:
            raise ValueError('Signature mismatch: '+hex(offset))
        windows.append(offset)
    if len(HOOKS)!=16 or windows!=[entry[0] for entry in WINDOWS] or windows[-1]!=0x172e52c:
        raise ValueError('Signature table differs from scripts/windows.py')
    for index,entry in enumerate(WINDOWS[:len(HOOKS)]):
        if f'pub const {entry[2]}: usize = {index};' not in source:
            raise ValueError('Hook index differs from scripts/windows.py: '+entry[2])
    # Every vtable word the plugin relies on, read from the pinned main (relocated words hold
    # main-relative offsets in the image).
    lib=(MOD/'core/src/window.rs').read_text()+(MOD/'core/src/menu.rs').read_text()
    const=lambda name:int(re.search(r'pub const '+name+r': u32 = (0x[0-9a-f]+);',lib)[1],16)
    word=lambda a:int.from_bytes(image[a:a+4],'little')
    forgame=re.search(r'pub const FORGAME_SLOTS[^=]*=\s*\[(.*?)\];',lib,re.S)[1]
    slots=[(int(a,16),int(b,16)) for a,b in re.findall(r'\((0x[0-9a-f]+), (0x[0-9a-f]+)\)',forgame)]
    menus=re.search(r'pub const MENU_SLOTS[^=]*=\s*\[(.*?)\];',lib,re.S)[1]
    menu_slots=[(const(v),int(a,16),int(b,16)) for v,a,b in re.findall(r'\((\w+), (0x[0-9a-f]+), (0x[0-9a-f]+)\)',
            menus)]
    if len(slots)!=5 or len(menu_slots)!=4:
        raise ValueError('Vtable slot tables changed')
    # The help bar's classes: each one's set-text slot 0x64 is the function the wrap's lookup copies.
    wrap=(MOD/'core/src/wrap.rs').read_text()
    bars=re.findall(r'HelpBar \{ vtable: (0x[0-9a-f]+), set_text: (0x[0-9a-f]+),',wrap)
    if len(bars)!=2:
        raise ValueError('Help bar class table changed')
    bar=[(int(v,16),0x64,int(f,16)) for v,f in bars]
    # The text classes: slot 0x14 is each one's GetDTI, returning a DTI that 0x547564 compares against.
    text_vtable=lambda name:int(re.search(r'pub const '+name+r': u32 = (0x[0-9a-f]+);',wrap)[1],16)
    get_dti={'OBJ_MESSAGE':0xa56ab8,'OBJ_TEXT':0xa56b4c,'INST_MESSAGE':0xa411ac,'INST_TEXT':0xa41218}
    text=[(text_vtable(name+'_VTABLE'),0x14,target) for name,target in get_dti.items()]
    # ForGame's update: not a start-up check, but the copy calls it directly, so the pinned main must hold it.
    rows_text=(MOD/'core/src/disabled.rs').read_text()
    update=[(const('FORGAME_VTABLE'),int(re.search(r'pub const SLOT_UPDATE: u32 = (0x[0-9a-f]+);',rows_text)[1],16),
             int(re.search(r'pub const FORGAME_UPDATE: u32 = (0x[0-9a-f]+);',rows_text)[1],16))]
    checked=[(const('FORGAME_VTABLE'),a,b) for a,b in slots]+update+menu_slots+bar+text
    for table,slot,target in checked:
        if word(table+slot)!=target:
            raise ValueError(f'Vtable {table:#x} slot {slot:#x} holds {word(table+slot):#x}, not {target:#x}')
    # Disabled rows: the redraw's page-row instances, and the color table 0x560e90 reads.
    rows=(MOD/'core/src/disabled.rs').read_text()
    row_table=int(re.search(r'pub const ROW_INSTANCES: u32 = (0x[0-9a-f]+);',rows)[1],16)
    if [word(row_table+4*i) for i in range(8)]!=[3,4,5,6,9,10,11,12]:
        raise ValueError('Options page-row instance table differs')
    if word(0x183f1bc)!=int(re.search(r'pub const COLORS: u32 = (0x[0-9a-f]+);',rows)[1],16):
        raise ValueError('Color table address differs from 0x560e90 GOT word')
    disasm=subprocess.check_output([Path(CONFIG['devkitarm'])/'bin/arm-none-eabi-objdump','-d',elf],text=True)
    writes=[line for line in disasm.splitlines() if GE_AFFECTING.search(line)]
    if writes:
        raise ValueError('GE-affecting instruction emitted: '+str(writes[:5]))
    # The C++ example builds for the Switch with the workspace's C++ plugin template flags and imports
    # nothing but the linker-provided GOT symbol.
    gxx=Path(CONFIG['devkitarm'])/'bin/arm-none-eabi-g++'
    example=CARGO_TARGET/'example.o'
    subprocess.run([gxx,'-std=c++17','-Wall','-Wextra','-Werror','-O2','-fPIC','-marm','-march=armv8-a+crc+crypto',
        '-mfloat-abi=softfp','-mfpu=crypto-neon-fp-armv8','-fno-exceptions','-fno-rtti','-fno-unwind-tables',
        '-fno-asynchronous-unwind-tables','-fno-threadsafe-statics','-fno-builtin','-fno-tree-loop-distribute-patterns',
        '-c',MOD/'examples/cpp/example.cpp','-o',example],check=True)
    undefined=set(subprocess.check_output([Path(CONFIG['devkitarm'])/'bin/arm-none-eabi-nm','-u',example],
                                          text=True).split())-{'U','_GLOBAL_OFFSET_TABLE_'}
    if undefined:
        raise ValueError('C++ example imports '+str(undefined))
    defined=subprocess.check_output([Path(CONFIG['devkitarm'])/'bin/arm-none-eabi-nm','-g','--defined-only',example],
                                    text=True)
    if not re.search(r' T purplelib_on_register$',defined,re.M):
        raise ValueError('C++ example does not define purplelib_on_register')
    expected={'romfs/nativeNX/plugins/'+NRO,'manifest.json'}
    package=BUILD_ROOT/'package'
    actual={str(p.relative_to(package)) for p in package.rglob('*') if p.is_file()}
    if actual!=expected:
        raise ValueError('Unexpected runtime payload files: '+str(actual))
    record('verify.json',{'status':'PASSED','nro_sha256':digest(path),'elf_sha256':digest(elf),
        'exports':sorted(exports),'strong_imports':sorted(imports),'signature_windows':[hex(w) for w in windows],
        'hook_addresses':[hex(h) for h in HOOKS],'hook_abi_bytes':24,'ordinary_hook_slot_bytes':16,
            'text_relocations':False,
        'ge_affecting_instructions':0,'runtime_test':'NOT RUN'})
    counts=f'{len(WINDOWS)} game windows, {len(checked)} vtable slots'
    print(f'PASS: native imports, C++ example, {counts}, GE audit, exports and payload inventory')
if __name__=='__main__':
    verify()
