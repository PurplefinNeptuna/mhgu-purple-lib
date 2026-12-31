#!/usr/bin/env python3
"""Run the built plugin's submenu y detour on the ARM emulator: s0 reaches the original even, everything the game
keeps comes back. Needs Unicorn: `../../tools/mwc-analysis-venv/bin/python tests/submenu_y.py` after a build."""
import struct
import subprocess
import sys
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parents[1] / 'scripts'))
from paths import BUILD_ROOT, CARGO_TARGET, CONFIG
import unicorn
from unicorn import arm_const as arm

MODULE, ORIGINAL, STACK = 0x31000000, 0x32000000, 0x41010000
HOOK = 16
elf = CARGO_TARGET / 'armv7a-none-eabi/release/libpurple_lib.so'
lines = subprocess.check_output([Path(CONFIG['devkitarm']) / 'bin/arm-none-eabi-nm', '-C', elf], text=True)
names = {line.split()[-1]: int(line.split()[0], 16) for line in lines.splitlines() if len(line.split()) == 3}
nro = (BUILD_ROOT / 'package/romfs/nativeNX/plugins/purple_lib.nro').read_bytes()
KEPT = [getattr(arm, f'UC_ARM_REG_R{i}') for i in [0, *range(4, 12)]] + [arm.UC_ARM_REG_SP, arm.UC_ARM_REG_LR]
KEPT += [getattr(arm, f'UC_ARM_REG_D{i}') for i in range(8, 16)]

def run(y, active):
    u = unicorn.Uc(unicorn.UC_ARCH_ARM, unicorn.UC_MODE_ARM)
    u.ctl_set_cpu_model(arm.UC_CPU_ARM_MAX)
    u.mem_map(MODULE, (len(nro) + 0xffff) // 0x1000 * 0x1000 + 0x10000)
    u.mem_write(MODULE, nro)
    u.mem_map(ORIGINAL, 0x1000)
    u.mem_map(STACK - 0x10000, 0x20000)
    u.mem_write(MODULE + names['purple_lib::ACTIVE'], bytes([active]))
    u.mem_write(MODULE + names['purple_lib::hooks::ORIGINALS'] + HOOK * 4, struct.pack('<I', ORIGINAL))
    u.reg_write(arm.UC_ARM_REG_C1_C0_2, 0xf00000)
    u.reg_write(arm.UC_ARM_REG_FPEXC, 0x40000000)
    for i, register in enumerate(KEPT[:9]):
        u.reg_write(register, 0x11220000 + i * 0x101)
    for i, register in enumerate(KEPT[11:]):
        u.reg_write(register, 0x4001000000000000 + i)
    u.reg_write(arm.UC_ARM_REG_SP, STACK)
    u.reg_write(arm.UC_ARM_REG_LR, 0x33000000)
    u.reg_write(arm.UC_ARM_REG_S0, struct.unpack('<I', struct.pack('<f', y))[0])
    before = [u.reg_read(register) for register in KEPT]
    u.emu_start(MODULE + names['submenu_y_tap'], ORIGINAL, count=10000)
    assert u.reg_read(arm.UC_ARM_REG_PC) == ORIGINAL, 'the original was not reached'
    assert [u.reg_read(register) for register in KEPT] == before, 'a kept register changed'
    return struct.unpack('<f', struct.pack('<I', u.reg_read(arm.UC_ARM_REG_S0)))[0]

for y, active, expected in [(317, 1, 316), (316, 1, 316), (316.5, 1, 316), (317, 0, 317)]:
    got = run(y, active)
    assert got == expected, (y, active, got)
print('PASS: submenu y detour, 4 cases')
