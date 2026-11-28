# Anchor Conformance Fixtures

Per ADR-0003, these fixtures **define** the grace-family anchor convention.
Each file is the first 131,072 bytes of one save slot's data (carved at BND4
offset `0x300 + slot*(0x280010) + 0x10`), enough to cover GaItems + the
detection window + the validation/assertion bytes.

Provenance (source files live in `Elden Ring save files/`, outside the repo):

| Fixture | Source | Slot | Source sha256[:16] | Fixture sha256[:16] |
|---|---|---|---|---|
| backup_2026-01-11_slot0 | ER0000-backup-2026-01-11.sl2 | 0 (Confessor, mid-game) | 420e4bc1fa843c9c | 227c621b10ec69c4 |
| backup_2026-01-11_slot1 | ER0000-backup-2026-01-11.sl2 | 1 (Wretch, tutorial kill only) | 420e4bc1fa843c9c | edf5befd7a7171fa |
| backup_2026-01-11_slot2 | ER0000-backup-2026-01-11.sl2 | 2 (V1, debug) | 420e4bc1fa843c9c | d5cfaf7a0af8c306 |
| backup_2026-01-11_slot3 | ER0000-backup-2026-01-11.sl2 | 3 (V2, debug) | 420e4bc1fa843c9c | 5ff8ffde195fe856 |
| backup_2026-01-11_slot4 | ER0000-backup-2026-01-11.sl2 | 4 (V3, negative control) | 420e4bc1fa843c9c | 65d0b48328daf272 |
| confessor_lvl93_slot0 | "Confessor - level 93 snapshot" | 0 | e67045fede31c503 | 3cfdd82573ab7c23 |
| b24_watchdog_before_slot0 | b24 capture (pre Watchdog kill) | 0 | d3fd0c00fea43a42 | b7940a4b29454c6a |
| b25_watchdog_after_slot0 | b25 capture (post Watchdog kill) | 0 | 69f07362014836b8 | e549db515f9e0df3 |

Key empirical facts these fixtures encode (2026-07-05 investigation):

- The pre-2026-07 "structural walk" overshot the flag region by ~146k bytes
  and reported `confident: true` unconditionally — the ~222k position it
  returned is a lookalike, not EventFlags.
- GaItems-end parsing is byte-exact (verified via the PlayerGameData name
  field at gaEnd+148 on slots 0-2).
- Grace-family base sits at gaEnd + ~35.1k..37.0k across all observed saves;
  the detection window is [gaEnd+30k, gaEnd+45k].
- Flag FAMILIES float independently per save (grace vs catacombs family:
  Δ0 on the Bee timeline save, Δ~77-141 on b24, more elsewhere) and even
  shift by different amounts within one save pair (b24→b25: GaItems +16,
  flag region +4). Byte-exact per-family bases require flip-pair analysis
  in the re-verification pipeline; the detected offset here is the
  grace-family base only.

## Six-digit fixtures (2026-11-28)

`erik_*_ef160k.bin` are different in kind from the files above: each is the first
163,840 bytes of the **flag region** (not the slot), so they feed
`ResolvedFlags::from_event_flags` directly. 163,840 bytes reach past block
position 149, the last six-digit block (`six_digit_rel_byte` in lib.rs). Used by
`tests/six_digit_conformance.rs`.

The saves are the Erik character (save slot 7) on 2026-11-28, rebuilt by
elden-map's `scripts/save-rewind.py` from the live save copy and the slot diffs
its save server records for every save (`slot_changes.jsonl`, `slot_diffs/`), then
cut at the flag region `detect_event_flags_offset` finds in the slot:

    python3 scripts/save-rewind.py --slot 7 --save <copy> --newest sd_005035 --count 200 --only sd_004925
    python3 scripts/save-rewind.py --slot 7 --save <copy> --newest sd_005035 --count 200 --only sd_004926

| Fixture | Save state | Flag region at slot offset | Source sha256[:16] | Fixture sha256[:16] |
|---|---|---|---|---|
| erik_before_sd004925 | after sd_004924, 17:20:19 UTC | 76,852 | 0ae180b00144957b | 303280c5a5818d42 |
| erik_after_sd004925 | after sd_004925, 17:21:41 UTC (the Mighty Shot drop picked up) | 76,852 | 64d4df10d3e3058d | d057d47212fe2fcd |
| erik_after_sd005035 | after sd_005035, 19:31:57 UTC (the live save copy itself) | 77,547 | e9c93ee55e099062 | 9cb270bc77f4d40c |

## Low-flag fixtures (2026-11-29)

`confessor_lvl98_2157z_ef160k.bin` and `bee_lvl112_2157z_ef160k.bin` are of the same kind as the Erik files: the first
163,840 bytes of the flag region, cut at the offset `detect_event_flags_offset` finds in the slot (elden-map
`scripts/flag-evidence/lib.ts`, `loadSlot`). Source: the save of 2026-11-28 21:57:43 UTC, frozen by elden-map as
`~/.cache/elden-map/derived/flag-evidence/inputs/ER0000-2026-11-28T2157Z.sl2`. Used by
`tests/low_flags_conformance.rs`: Confessor holds Godrick's and Radahn's Great Runes, Bee holds Godrick's Great Rune,
Rennala's Remembrance and the Great Rune of the Unborn, and their lot flags (191, 172, 197) must read set exactly there.

| Fixture | Character | Flag region at slot offset | World-state-b base in the region | Source sha256[:16] | Fixture sha256[:16] |
|---|---|---|---|---|---|
| confessor_lvl98_2157z | Confessor, slot 0, level 98 | 82,157 | 146,702 | 5621341218e91a62 | d1084a78f5f8d851 |
| bee_lvl112_2157z | Bee, slot 5, level 112 | 82,127 | 146,818 | 5621341218e91a62 | 61f79d2d20af555c |
