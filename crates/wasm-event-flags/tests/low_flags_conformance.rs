//! Low flags (0-9999) read on world-state-b's base: the game's blocks 0-9 sit at
//! block positions 50-59 (`low_rel_byte` in lib.rs).
//!
//! The fixtures are real bytes, the first 163,840 bytes of the flag region of three
//! characters (provenance in `fixtures/README.md`). The lot flags of three unique
//! boss rewards must read set exactly on the characters who hold the reward:
//! Godrick's Great Rune (lot flag 191) on Confessor and Bee, Radahn's Great Rune
//! (172) on Confessor, Rennala's Remembrance and Great Rune of the Unborn (197) on
//! Bee, and none of them on Erik. A base off by one block reads other bits.

use wasm_event_flags::{
    flag_offset_in_ef, low_flag_state, low_rel_byte, world_state_flag_state, FlagState,
    ResolvedFlags, FAMILY_CODE_LOW, FAMILY_CODE_WORLD_STATE, LOW_END,
};

const CONFESSOR: &[u8] = include_bytes!("fixtures/confessor_lvl98_2157z_ef160k.bin");
const BEE: &[u8] = include_bytes!("fixtures/bee_lvl112_2157z_ef160k.bin");
const ERIK: &[u8] = include_bytes!("fixtures/erik_after_sd005035_ef160k.bin");

fn low(ef: &[u8], id: u32) -> FlagState {
    ResolvedFlags::from_event_flags(ef).expect("origin resolves").low(id)
}

#[test]
fn great_rune_lots_read_set_exactly_where_the_runes_are_held() {
    let cases: [(&str, &[u8], [FlagState; 3]); 3] = [
        ("Confessor", CONFESSOR, [FlagState::Set, FlagState::Set, FlagState::Clear]),
        ("Bee", BEE, [FlagState::Set, FlagState::Clear, FlagState::Set]),
        ("Erik", ERIK, [FlagState::Clear, FlagState::Clear, FlagState::Clear]),
    ];
    for (name, ef, want) in cases {
        let got = [low(ef, 191), low(ef, 172), low(ef, 197)];
        assert_eq!(got, want, "{name}: lot flags 191, 172, 197");
    }
}

/// The low flags use the bytes `world_state` reads for ids 50000-59999, which name no
/// game flag; the two readers and the address export agree bit for bit.
#[test]
fn low_flags_are_the_bytes_of_world_state_ids_50000_to_59999() {
    for ef in [CONFESSOR, BEE, ERIK] {
        for id in 0..LOW_END {
            assert_eq!(low_flag_state(ef, id), world_state_flag_state(ef, id + 50_000), "id {id}");
            let a = flag_offset_in_ef(ef, id, FAMILY_CODE_LOW);
            let b = flag_offset_in_ef(ef, id + 50_000, FAMILY_CODE_WORLD_STATE);
            assert!(a.valid && b.valid, "id {id} resolves");
            assert_eq!((a.byte_offset, a.bit_position), (b.byte_offset, b.bit_position), "id {id}");
        }
    }
}

#[test]
fn ids_from_10000_are_not_low_flags() {
    assert_eq!(low_rel_byte(LOW_END), None);
    assert_eq!(low_rel_byte(191), Some(23));
    assert_eq!(low(CONFESSOR, 10_000), FlagState::Unknown);
    assert!(!flag_offset_in_ef(CONFESSOR, 10_000, FAMILY_CODE_LOW).valid);
}
