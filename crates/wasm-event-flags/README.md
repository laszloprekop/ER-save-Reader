# wasm-event-flags

WebAssembly module for Elden Ring EventFlags offset detection.

## Purpose

This crate is the **single source of truth** for detecting the EventFlags section offset within character slot data. It is used by:

- **ER-save-Reader** - Native Rust (via Cargo dependency)
- **elden-map** - WebAssembly (compiled with wasm-pack)

## Building

### Native (for ER-save-Reader)

```bash
# From workspace root
cargo build -p wasm-event-flags
```

### WASM (for elden-map)

```bash
# From this directory
wasm-pack build --target web --out-dir ../../../elden-map/wasm-event-flags
```

If wasm-pack stops at `wasm-opt` with "Bulk memory operations require bulk memory" (2026-11-28: its
bundled wasm-opt 117 is older than rustc 1.92, which emits bulk-memory instructions), the unoptimised
`.wasm` and its bindings are already written. Optimise it by hand and keep the bindings from the same
build:

```bash
~/Library/Caches/.wasm-pack/wasm-opt-*/bin/wasm-opt <out-dir>/wasm_event_flags_bg.wasm -O \
  --enable-bulk-memory --enable-nontrapping-float-to-int --enable-sign-ext \
  --enable-mutable-globals --enable-reference-types --enable-multivalue \
  -o <out-dir>/wasm_event_flags_bg.wasm
```

elden-map keeps one hand edit in `wasm_event_flags.d.ts` ("ADR SAVE-0008", its repo-prefixed ADR
ids); building into a scratch folder and copying the four `wasm_event_flags*` files keeps it and
elden-map's own `.gitignore`, `README.md` and `package.json` in that folder.

## API

### Rust (Native)

```rust
use wasm_event_flags::detect_event_flags_offset_impl;

let result = detect_event_flags_offset_impl(&slot_data);
println!("EventFlags at offset: {}", result.offset);
```

### JavaScript (WASM)

```javascript
import init, { detect_event_flags_offset } from './wasm_event_flags.js'

await init()
const result = detect_event_flags_offset(slotData)
console.log('EventFlags at offset:', result.offset)
result.free()
```

## Algorithm

1. Search from `0x12000` for offsets where all tier-1 grace flags are SET
2. Among candidates, prefer offsets where late-game graces are NOT SET
3. Return first perfect match, or best scoring candidate

## Documentation

See `../../docs/WASM-EVENT-FLAGS.md` for detailed documentation.
