# vectopop

fast positional popcount for large slices on linux x86_64.

it counts how many times each bit position is set across a slice of `u8`, `u16`, `u32`, or `u64`.

use it when you need very high throughput for batch bit counting, bit statistics, bitmap analytics or similar low-level data processing.

it is most useful for medium and large inputs where simd dispatch can pay off.

## quick use

add the crate to your `cargo.toml` and call the function that matches your input type.

```toml
[dependencies]
vectopop = "0.2.0"
```

```rust
use vectopop::pospop8;

let bytes = [0b0000_1111_u8, 0b0000_0011];
let counts = pospop8(&bytes);

assert_eq!(counts[0], 2);
assert_eq!(counts[1], 2);
assert_eq!(counts[2], 1);
assert_eq!(counts[3], 1);
```

`pospop8`, `pospop16`, `pospop32`, and `pospop64` return an array of per-bit counts.

use the `_inplace` variants if you want to reuse an output buffer:

```rust
use vectopop::pospop64_inplace;

let input = [1_u64, 3_u64, 7_u64];
let mut out = [0_u64; 64];
pospop64_inplace(&mut out, &input);
```

## license

this crate is distributed under the BSD-2-Clause license. see `LICENSE`.

the x86_64 assembly kernels in `asm/` are copied from `pospop/src.c`, and parts
of `src/lib.rs` are derived from `pospop/src.c/dispatch.c`.

original upstream work:

- Robert Clausecker <fuz@fuz.su>
- `https://github.com/clausecker/pospop`
