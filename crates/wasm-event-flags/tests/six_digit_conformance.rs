//! Six-digit flags (100000-599999) read on world-state-b's base: block 10*k of
//! 1000 flags at block position 90+k (`six_digit_rel_byte` in lib.rs).
//!
//! The fixtures are real bytes, the first 163,840 bytes of the flag region of the
//! Erik character (save slot 7) at three saves of 2026-11-28 (provenance in
//! `fixtures/README.md`): before and after the save in which the Mighty Shot drop
//! (540140) was picked up, and a save 110 saves later. Between the first two,
//! exactly one six-digit flag changed, and it is the one the player had just
//! earned in that drop's tile. A base or position off by one byte or one block
//! would read a different bit, so the exact sets asserted below pin the layout.

use wasm_event_flags::{
    flag_offset_in_ef, six_digit_flag_state, six_digit_rel_byte, world_state_flag_state,
    FlagState, ResolvedFlags, FAMILY_CODE_SIX_DIGIT, FAMILY_CODE_WORLD_STATE, SIX_DIGIT_END,
    SIX_DIGIT_FIRST,
};

const BEFORE: &[u8] = include_bytes!("fixtures/erik_before_sd004925_ef160k.bin");
const AFTER: &[u8] = include_bytes!("fixtures/erik_after_sd004925_ef160k.bin");
const LATER: &[u8] = include_bytes!("fixtures/erik_after_sd005035_ef160k.bin");

/// Every set six-digit flag in a region, in id order.
fn set_six_digit(ef: &[u8]) -> Vec<u32> {
    let flags = ResolvedFlags::from_event_flags(ef).expect("Erik's origin resolves");
    (SIX_DIGIT_FIRST..SIX_DIGIT_END)
        .filter(|&id| flags.six_digit(id) == FlagState::Set)
        .collect()
}

/// The flags set before the Mighty Shot save: three purchases from Merchant Kale
/// (150100 Torch, 150130 Telescope, 150190 Arrow, and 150193, which the extract
/// names no item for), two quest rewards (400357, 400390 Lone Wolf Ashes) and
/// 520330 (Flamedrake Talisman).
const ERIK_BEFORE: &[u32] = &[150100, 150130, 150190, 150193, 400357, 400390, 520330];

#[test]
fn the_mighty_shot_save_turns_on_exactly_its_drop_flag() {
    assert_eq!(set_six_digit(BEFORE), ERIK_BEFORE);
    let mut after = ERIK_BEFORE.to_vec();
    after.push(540140);
    after.sort();
    assert_eq!(set_six_digit(AFTER), after, "the save after the kill adds 540140 and nothing else");
}

/// 110 saves later the five flags `scripts/flag-block-history.ts` (elden-map)
/// saw turn on, each in the save where the player stood at the thing it names,
/// are set, and nothing else has changed.
#[test]
fn later_saves_add_the_five_flips_the_history_walk_found() {
    let mut later = ERIK_BEFORE.to_vec();
    // 150670 Smithing Stone [1] bought in East Limgrave, with 150671 beside it;
    // 400190 Spirit Jellyfish Ashes; 540118 Sacred Blade, 540140 Mighty Shot and
    // 540146 (a Somber Smithing Stone [1] drop).
    later.extend([150670, 150671, 400190, 540118, 540140, 540146]);
    later.sort();
    assert_eq!(set_six_digit(LATER), later);
}

/// The layout in one place: block 540 at block position 144, which is 94 blocks
/// above world-state-b's base, and the bit within a byte as everywhere else.
#[test]
fn the_position_rule() {
    assert_eq!(six_digit_rel_byte(540_140), Some(94 * 125 + 140 / 8));
    assert_eq!(six_digit_rel_byte(100_000), Some(50 * 125), "block 100 at position 100");
    assert_eq!(six_digit_rel_byte(590_999), Some(99 * 125 + 999 / 8), "block 590 at position 149");

    // Erik's Mighty Shot bit, as the history walk found it: 11,767 bytes above
    // world-state-b's base, bit 3 counting from the least significant.
    let ws = flag_offset_in_ef(AFTER, 50_000, FAMILY_CODE_WORLD_STATE);
    let off = flag_offset_in_ef(AFTER, 540_140, FAMILY_CODE_SIX_DIGIT);
    assert!(ws.valid && off.valid);
    assert_eq!(off.byte_offset - ws.byte_offset, 11_767);
    assert_eq!(off.bit_position, 3);
    assert_eq!(AFTER[off.byte_offset as usize] >> off.bit_position & 1, 1);
    assert_eq!(BEFORE[off.byte_offset as usize] >> off.bit_position & 1, 0);
}

/// Ids outside the covered range, or in the nine unallocated blocks after each
/// block, have no position: Unknown, never Clear.
#[test]
fn ids_without_a_position_read_unknown() {
    let flags = ResolvedFlags::from_event_flags(LATER).unwrap();
    for id in [99_999, 541_000, 549_999, 600_000, 710_590, 1_042_370_800, 50_000] {
        assert_eq!(six_digit_rel_byte(id), None, "{id}");
        assert_eq!(flags.six_digit(id), FlagState::Unknown, "{id}");
        assert!(!flag_offset_in_ef(LATER, id, FAMILY_CODE_SIX_DIGIT).valid, "{id}");
    }
    // And a region whose origin cannot be resolved answers Unknown for a covered id.
    assert_eq!(six_digit_flag_state(&[0u8; 40_000], 540_140), -1);
}

/// The export and the method agree, and the world-state reader beside it is
/// unchanged by sharing its base.
#[test]
fn the_export_agrees_with_the_method_and_world_state_is_untouched() {
    let flags = ResolvedFlags::from_event_flags(LATER).unwrap();
    for id in [150_670, 400_190, 540_118, 540_140, 540_141, 580_000, 541_000, 600_000] {
        assert_eq!(six_digit_flag_state(LATER, id), flags.six_digit(id).as_i32(), "{id}");
    }
    assert_eq!(world_state_flag_state(LATER, 76_101), flags.world_state(76_101).as_i32());
}
