//! The hook installer: the displaced-word whitelist, trampolines, restores, rollback and chaining.
use std::collections::BTreeMap;
use purple_lib_core::install::*;

#[test]
fn the_whitelist_refuses_writes_to_pc_and_pc_relative_loads() {
    assert!(relocatable(0xe3a00000), "mov r0, #0");
    assert!(!relocatable(0xe3a0f000), "mov pc, #0");
    assert!(!relocatable(0xe59f0034), "ldr r0, [pc, #0x34]");
    assert!(!relocatable(0x03a00000), "conditional");
    assert!(relocatable(0xed2d8b02), "vpush {{d8}}");
    assert!(!relocatable(0xed2d8b01), "fstmdbx, an odd word count");
    assert!(!relocatable(0xed2d8a01), "vpush {{s16}}, single precision is not in the form");
}

#[test]
fn the_trampoline_must_hold_the_displaced_words_and_jump_to_target_plus_8() {
    let original = [0xe92d48f0, 0xe1a04001];
    assert!(trampoline_ok(&[original[0], original[1], LDR_PC, 0x1008], &original, 0x1000));
    assert!(!trampoline_ok(&[original[0], original[1], LDR_PC, 0x1004], &original, 0x1000));
    assert!(!trampoline_ok(&[original[1], original[0], LDR_PC, 0x1008], &original, 0x1000));
}

#[test]
fn only_our_branch_or_the_original_may_be_restored() {
    let original = [0xe92d48f0, 0xe1a04001];
    assert!(may_restore(&original, &original, 0x3000));
    assert!(may_restore(&[LDR_PC, 0x3000], &original, 0x3000));
    assert!(!may_restore(&[LDR_PC, 0x4000], &original, 0x3000));
    assert!(!may_restore(&[0xe3a00000, original[1]], &original, 0x3000));
}

// ---- install ----
const RECIPES: [HookSpec; 3] = [
    HookSpec { target: 0x1000, detour: 0x3000, expected: [0xe92d48f0, 0xe1a04001], chains: false },
    HookSpec { target: 0x1100, detour: 0x3100, expected: [0xe1a02000, 0xe3a00000], chains: false },
    HookSpec { target: 0x1200, detour: 0x3200, expected: [0xe92d4010, 0xe1a04000], chains: false },
];
#[derive(Default)]
struct Fake {
    memory: BTreeMap<u32, u32>,
    plants: u32,
    fail_plant: Option<usize>,
    restore_failure: bool,
    order: Vec<usize>,
}
impl Fake {
    fn new() -> Self {
        let mut f = Self::default();
        for h in RECIPES {
            f.memory.insert(h.target, h.expected[0]);
            f.memory.insert(h.target + 4, h.expected[1]);
        }
        f
    }
    fn baseline(&self) -> bool {
        RECIPES.iter().all(|h| self.memory[&h.target] == h.expected[0] && self.memory[&(h.target + 4)] == h.expected[1])
    }
}
impl Platform for Fake {
    fn read(&self, a: u32) -> u32 {
        self.memory[&a]
    }
    fn plant(&mut self, i: usize, h: &HookSpec) -> bool {
        self.plants += 1;
        self.memory.insert(h.target + 4, h.detour); // A failure can follow a partial write.
        if self.fail_plant == Some(i) {
            return false;
        }
        self.memory.insert(h.target, LDR_PC);
        true
    }
    fn restore(&mut self, i: usize, h: &HookSpec) -> bool {
        self.order.push(i);
        if self.restore_failure {
            return false;
        }
        self.memory.insert(h.target, h.expected[0]);
        self.memory.insert(h.target + 4, h.expected[1]);
        true
    }
}

#[test]
fn every_publication_failure_restores_the_baseline_in_reverse() {
    let mut f = Fake::new();
    assert_eq!(install(&mut f, &RECIPES), Ok(()));
    assert_eq!(f.plants, 3);
    for fail in 0..3 {
        let mut x = Fake::new();
        x.fail_plant = Some(fail);
        assert_eq!(install(&mut x, &RECIPES), Err(InstallError::PublicationFailure));
        assert!(x.baseline());
        assert_eq!(x.order, (0..=fail).rev().collect::<Vec<_>>());
    }
}

#[test]
fn rejection_happens_before_any_write() {
    for scenario in 0..5 {
        let mut x = Fake::new();
        let mut hs = RECIPES;
        match scenario {
            0 => hs[0].target |= 1,
            1 => hs[1].target = hs[0].target + 4,
            2 => hs[0].detour |= 1,
            3 => hs[0].expected[0] ^= 1,
            4 => {
                hs[0].expected[1] = 0xe59f0034;
                x.memory.insert(0x1004, hs[0].expected[1]);
            }
            _ => {}
        }
        assert!(install(&mut x, &hs).is_err(), "scenario {scenario}");
        assert_eq!(x.plants, 0);
    }
}

#[test]
fn a_failed_rollback_is_never_reported_as_vanilla() {
    let mut x = Fake::new();
    x.fail_plant = Some(2);
    x.restore_failure = true;
    assert_eq!(install(&mut x, &RECIPES), Err(InstallError::RestoreFailure));
    assert_eq!(x.order, [2, 1, 0]);
}

#[test]
fn a_chaining_hook_accepts_only_a_foreign_forge_entry_hook() {
    let mut expected = [0u8; 64];
    expected.iter_mut().enumerate().for_each(|(i, b)| *b = i as u8);
    let mut hooked = expected;
    hooked[..4].copy_from_slice(&LDR_PC.to_le_bytes());
    hooked[4..8].copy_from_slice(&0x0320_1000u32.to_le_bytes());
    let check = |w: [u8; 64], chains| window_matches(|i| w[i as usize], &expected, chains);
    assert!(check(expected, true) && check(expected, false));
    assert!(check(hooked, true));
    assert!(!check(hooked, false), "a hook that replaces behavior stays exact");
    let mut stray = expected;
    stray[0] ^= 1;
    assert!(!check(stray, true));
    let mut later = hooked;
    later[8] ^= 1;
    assert!(!check(later, true), "past the entry hook the bytes stay exact");
}

#[test]
fn a_site_check_ignores_a_foreign_hook_right_after_the_site() {
    // The MHGU SDK hooks 0x56e810, the function after the 0x56e808 window's thunk; start-up compares
    // only a hook site's 8 bytes and the build ID, so a hook past them is never seen.
    let mut site = [0u8; 64];
    site.iter_mut().enumerate().for_each(|(i, b)| *b = i as u8);
    let mut live = site;
    live[8..12].copy_from_slice(&LDR_PC.to_le_bytes());
    live[12..16].copy_from_slice(&0x0320_1000u32.to_le_bytes());
    assert!(window_matches(|i| live[i as usize], &site[..8], false));
    assert!(!window_matches(|i| live[i as usize], &site[..], true));
}

#[test]
fn a_foreign_entry_hook_passes_the_relocation_check_only_when_chaining() {
    let mut x = Fake::new();
    let mut hs = RECIPES;
    hs[0].expected = [LDR_PC, 0x0320_1000];
    x.memory.insert(hs[0].target, LDR_PC);
    x.memory.insert(hs[0].target + 4, 0x0320_1000);
    assert_eq!(install(&mut x, &hs), Err(InstallError::UnsafeInstruction));
    assert_eq!(x.plants, 0);
    hs[0].chains = true;
    assert_eq!(install(&mut x, &hs), Ok(()));
}
