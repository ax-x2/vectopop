// SPDX-License-Identifier: BSD-2-Clause
//
// This crate includes code copied from or derived from the `pospop` project by
// Robert Clausecker <fuz@fuz.su>. The x86_64 assembly backends are copied from
// `pospop/src.c/*`, and the backend selection logic in this file is derived
// from `pospop/src.c/dispatch.c`.

#![forbid(unsafe_op_in_unsafe_fn)]

#[cfg(not(all(target_arch = "x86_64", target_os = "linux")))]
compile_error!("vectopop currently supports x86_64 linux only.");

use core::mem::size_of;
use std::sync::OnceLock;

const SHORT_INPUT_BYTES: usize = 128;
const SIMD_CHUNK_BYTES: usize = 523_264;

#[cfg_attr(not(test), allow(dead_code))]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum BackendFamily {
    Sse2,
    Avx2,
    Avx512,
}

static DISPATCH: OnceLock<BackendFamily> = OnceLock::new();

#[inline]
fn dispatch() -> BackendFamily {
    *DISPATCH.get_or_init(resolve_dispatch)
}

#[inline]
fn resolve_dispatch() -> BackendFamily {
    if std::is_x86_feature_detected!("bmi2")
        && std::is_x86_feature_detected!("avx512f")
        && std::is_x86_feature_detected!("avx512bw")
    {
        BackendFamily::Avx512
    } else if std::is_x86_feature_detected!("bmi2") && std::is_x86_feature_detected!("avx2") {
        BackendFamily::Avx2
    } else {
        BackendFamily::Sse2
    }
}

macro_rules! define_pospop_api {
    (
        $name:ident,
        $name_inplace:ident,
        $ty:ty,
        $bits:expr,
        $scalar_impl:ident,
        $sse2_impl:ident,
        $avx2_impl:ident,
        $avx512_impl:ident
    ) => {
        #[inline]
        pub fn $name(input: &[$ty]) -> [u64; $bits] {
            let mut out = [0_u64; $bits];
            $name_inplace(&mut out, input);
            out
        }

        #[inline]
        pub fn $name_inplace(out: &mut [u64; $bits], input: &[$ty]) {
            out.fill(0);

            if input.len().saturating_mul(size_of::<$ty>()) < SHORT_INPUT_BYTES {
                $scalar_impl(out, input);
                return;
            }

            match dispatch() {
                BackendFamily::Sse2 => $sse2_impl(out, input),
                BackendFamily::Avx2 => $avx2_impl(out, input),
                BackendFamily::Avx512 => $avx512_impl(out, input),
            }
        }
    };
}

define_pospop_api!(
    pospop8,
    pospop8_inplace,
    u8,
    8,
    count8_scalar,
    count8_sse2,
    count8_avx2,
    count8_avx512
);
define_pospop_api!(
    pospop16,
    pospop16_inplace,
    u16,
    16,
    count16_scalar,
    count16_sse2,
    count16_avx2,
    count16_avx512
);
define_pospop_api!(
    pospop32,
    pospop32_inplace,
    u32,
    32,
    count32_scalar,
    count32_sse2,
    count32_avx2,
    count32_avx512
);
define_pospop_api!(
    pospop64,
    pospop64_inplace,
    u64,
    64,
    count64_scalar,
    count64_sse2,
    count64_avx2,
    count64_avx512
);

unsafe extern "C" {
    fn count8sse2(out: *mut u64, input: *const u8, len: usize);
    fn count16sse2(out: *mut u64, input: *const u16, len: usize);
    fn count32sse2(out: *mut u64, input: *const u32, len: usize);
    fn count64sse2(out: *mut u64, input: *const u64, len: usize);

    fn count8avx2(out: *mut u64, input: *const u8, len: usize);
    fn count16avx2(out: *mut u64, input: *const u16, len: usize);
    fn count32avx2(out: *mut u64, input: *const u32, len: usize);
    fn count64avx2(out: *mut u64, input: *const u64, len: usize);

    fn count8avx512(out: *mut u64, input: *const u8, len: usize);
    fn count16avx512(out: *mut u64, input: *const u16, len: usize);
    fn count32avx512(out: *mut u64, input: *const u32, len: usize);
    fn count64avx512(out: *mut u64, input: *const u64, len: usize);
}

#[inline]
fn count8_sse2(out: &mut [u64; 8], input: &[u8]) {
    for chunk in input.chunks(SIMD_CHUNK_BYTES) {
        unsafe { count8sse2(out.as_mut_ptr(), chunk.as_ptr(), chunk.len()) };
    }
}

#[inline]
fn count16_sse2(out: &mut [u64; 16], input: &[u16]) {
    for chunk in input.chunks(SIMD_CHUNK_BYTES / size_of::<u16>()) {
        unsafe { count16sse2(out.as_mut_ptr(), chunk.as_ptr(), chunk.len()) };
    }
}

#[inline]
fn count32_sse2(out: &mut [u64; 32], input: &[u32]) {
    for chunk in input.chunks(SIMD_CHUNK_BYTES / size_of::<u32>()) {
        unsafe { count32sse2(out.as_mut_ptr(), chunk.as_ptr(), chunk.len()) };
    }
}

#[inline]
fn count64_sse2(out: &mut [u64; 64], input: &[u64]) {
    for chunk in input.chunks(SIMD_CHUNK_BYTES / size_of::<u64>()) {
        unsafe { count64sse2(out.as_mut_ptr(), chunk.as_ptr(), chunk.len()) };
    }
}

#[inline]
fn count8_avx2(out: &mut [u64; 8], input: &[u8]) {
    for chunk in input.chunks(SIMD_CHUNK_BYTES) {
        unsafe { count8avx2(out.as_mut_ptr(), chunk.as_ptr(), chunk.len()) };
    }
}

#[inline]
fn count16_avx2(out: &mut [u64; 16], input: &[u16]) {
    for chunk in input.chunks(SIMD_CHUNK_BYTES / size_of::<u16>()) {
        unsafe { count16avx2(out.as_mut_ptr(), chunk.as_ptr(), chunk.len()) };
    }
}

#[inline]
fn count32_avx2(out: &mut [u64; 32], input: &[u32]) {
    for chunk in input.chunks(SIMD_CHUNK_BYTES / size_of::<u32>()) {
        unsafe { count32avx2(out.as_mut_ptr(), chunk.as_ptr(), chunk.len()) };
    }
}

#[inline]
fn count64_avx2(out: &mut [u64; 64], input: &[u64]) {
    for chunk in input.chunks(SIMD_CHUNK_BYTES / size_of::<u64>()) {
        unsafe { count64avx2(out.as_mut_ptr(), chunk.as_ptr(), chunk.len()) };
    }
}

#[inline]
fn count8_avx512(out: &mut [u64; 8], input: &[u8]) {
    for chunk in input.chunks(SIMD_CHUNK_BYTES) {
        unsafe { count8avx512(out.as_mut_ptr(), chunk.as_ptr(), chunk.len()) };
    }
}

#[inline]
fn count16_avx512(out: &mut [u64; 16], input: &[u16]) {
    for chunk in input.chunks(SIMD_CHUNK_BYTES / size_of::<u16>()) {
        unsafe { count16avx512(out.as_mut_ptr(), chunk.as_ptr(), chunk.len()) };
    }
}

#[inline]
fn count32_avx512(out: &mut [u64; 32], input: &[u32]) {
    for chunk in input.chunks(SIMD_CHUNK_BYTES / size_of::<u32>()) {
        unsafe { count32avx512(out.as_mut_ptr(), chunk.as_ptr(), chunk.len()) };
    }
}

#[inline]
fn count64_avx512(out: &mut [u64; 64], input: &[u64]) {
    for chunk in input.chunks(SIMD_CHUNK_BYTES / size_of::<u64>()) {
        unsafe { count64avx512(out.as_mut_ptr(), chunk.as_ptr(), chunk.len()) };
    }
}

macro_rules! define_safe_counter {
    ($name:ident, $ty:ty, $bits:expr) => {
        #[inline]
        fn $name(counts: &mut [u64; $bits], input: &[$ty]) {
            for &value in input {
                let word = value as u64;
                let mut bit = 0;
                while bit < $bits {
                    counts[bit] += (word >> bit) & 1;
                    bit += 1;
                }
            }
        }
    };
}

define_safe_counter!(count8_safe, u8, 8);
define_safe_counter!(count16_safe, u16, 16);
define_safe_counter!(count32_safe, u32, 32);
define_safe_counter!(count64_safe, u64, 64);

#[inline]
fn count8_scalar(counts: &mut [u64; 8], input: &[u8]) {
    count8_safe(counts, input);
}

#[inline]
fn count16_scalar(counts: &mut [u64; 16], input: &[u16]) {
    count16_safe(counts, input);
}

#[inline]
fn count32_scalar(counts: &mut [u64; 32], input: &[u32]) {
    count32_safe(counts, input);
}

#[inline]
fn count64_scalar(counts: &mut [u64; 64], input: &[u64]) {
    count64_safe(counts, input);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Clone, Copy)]
    struct XorShift64(u64);

    impl XorShift64 {
        #[inline]
        fn next_u64(&mut self) -> u64 {
            let mut x = self.0;
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            self.0 = x;
            x
        }
    }

    fn random_bytes(len: usize, seed: u64) -> Vec<u8> {
        let mut rng = XorShift64(seed);
        let mut out = vec![0_u8; len];
        for byte in &mut out {
            *byte = rng.next_u64() as u8;
        }
        out
    }

    fn random_u16(len: usize, seed: u64) -> Vec<u16> {
        let mut rng = XorShift64(seed);
        let mut out = vec![0_u16; len];
        for item in &mut out {
            *item = rng.next_u64() as u16;
        }
        out
    }

    fn random_u32(len: usize, seed: u64) -> Vec<u32> {
        let mut rng = XorShift64(seed);
        let mut out = vec![0_u32; len];
        for item in &mut out {
            *item = rng.next_u64() as u32;
        }
        out
    }

    fn random_u64(len: usize, seed: u64) -> Vec<u64> {
        let mut rng = XorShift64(seed);
        let mut out = vec![0_u64; len];
        for item in &mut out {
            *item = rng.next_u64();
        }
        out
    }

    #[test]
    fn dispatch_picks_a_simd_backend() {
        assert!(matches!(
            dispatch(),
            BackendFamily::Sse2 | BackendFamily::Avx2 | BackendFamily::Avx512
        ));
    }

    #[test]
    fn pospop8_matches_scalar_reference() {
        let cases = [
            0_usize, 1, 2, 7, 8, 15, 16, 31, 32, 63, 64, 95, 96, 127, 128, 255, 511,
        ];
        for &len in &cases {
            let data = random_bytes(len + 7, len as u64 + 1);
            for offset in 0..data.len().min(8) {
                let slice = &data[offset..];
                let mut expected = [0_u64; 8];
                count8_scalar(&mut expected, slice);
                assert_eq!(pospop8(slice), expected, "len={len} offset={offset}");
            }
        }
    }

    #[test]
    fn pospop16_matches_scalar_reference() {
        let cases = [0_usize, 1, 2, 3, 4, 7, 8, 15, 16, 31, 32, 63, 64, 127, 255];
        for &len in &cases {
            let data = random_u16(len, 0x1000 + len as u64);
            let mut expected = [0_u64; 16];
            count16_scalar(&mut expected, &data);
            assert_eq!(pospop16(&data), expected, "len={len}");
        }
    }

    #[test]
    fn pospop32_matches_scalar_reference() {
        let cases = [0_usize, 1, 2, 3, 4, 7, 8, 15, 16, 31, 32, 63, 64, 127, 255];
        for &len in &cases {
            let data = random_u32(len, 0x2000 + len as u64);
            let mut expected = [0_u64; 32];
            count32_scalar(&mut expected, &data);
            assert_eq!(pospop32(&data), expected, "len={len}");
        }
    }

    #[test]
    fn pospop64_matches_scalar_reference() {
        let cases = [0_usize, 1, 2, 3, 4, 7, 8, 15, 16, 31, 32, 63, 64, 127];
        for &len in &cases {
            let data = random_u64(len, 0x3000 + len as u64);
            let mut expected = [0_u64; 64];
            count64_scalar(&mut expected, &data);
            assert_eq!(pospop64(&data), expected, "len={len}");
        }
    }

    #[test]
    fn inplace_zeroes_existing_output() {
        let input = [0xff_u8, 0x01, 0x80, 0x55];
        let mut out = [7_u64; 8];
        pospop8_inplace(&mut out, &input);
        assert_eq!(out, pospop8(&input));
    }

    #[test]
    fn all_ones_layout_is_correct() {
        let input8 = [u8::MAX; 64];
        let input16 = [u16::MAX; 64];
        let input32 = [u32::MAX; 64];
        let input64 = [u64::MAX; 64];

        assert_eq!(pospop8(&input8), [64; 8]);
        assert_eq!(pospop16(&input16), [64; 16]);
        assert_eq!(pospop32(&input32), [64; 32]);
        assert_eq!(pospop64(&input64), [64; 64]);
    }

    #[test]
    fn large_inputs_match_naive_reference() {
        let data8 = random_bytes((SIMD_CHUNK_BYTES + 8192) + 3, 0x8000);
        let data16 = random_u16((SIMD_CHUNK_BYTES / size_of::<u16>()) + 4096, 0x8001);
        let data32 = random_u32((SIMD_CHUNK_BYTES / size_of::<u32>()) + 2048, 0x8002);
        let data64 = random_u64((SIMD_CHUNK_BYTES / size_of::<u64>()) + 1024, 0x8003);

        let mut expected8 = [0_u64; 8];
        let mut expected16 = [0_u64; 16];
        let mut expected32 = [0_u64; 32];
        let mut expected64 = [0_u64; 64];

        count8_safe(&mut expected8, &data8);
        count16_safe(&mut expected16, &data16);
        count32_safe(&mut expected32, &data32);
        count64_safe(&mut expected64, &data64);

        assert_eq!(pospop8(&data8), expected8);
        assert_eq!(pospop16(&data16), expected16);
        assert_eq!(pospop32(&data32), expected32);
        assert_eq!(pospop64(&data64), expected64);
    }

    #[test]
    fn threshold_boundary_matches_scalar_reference() {
        let lens = [
            SHORT_INPUT_BYTES - 1,
            SHORT_INPUT_BYTES,
            SHORT_INPUT_BYTES + 1,
        ];

        for &len in &lens {
            let data8 = random_bytes(len + 7, 0x9000 + len as u64);
            for offset in 0..8 {
                let slice = &data8[offset..offset + len];
                let mut expected = [0_u64; 8];
                count8_safe(&mut expected, slice);
                assert_eq!(pospop8(slice), expected, "u8 len={len} offset={offset}");
            }

            let data16 = random_u16((len / size_of::<u16>()) + 1, 0x9100 + len as u64);
            let slice16 = &data16[..len / size_of::<u16>()];
            let mut expected16 = [0_u64; 16];
            count16_safe(&mut expected16, slice16);
            assert_eq!(pospop16(slice16), expected16, "u16 len={len}");

            let data32 = random_u32((len / size_of::<u32>()) + 1, 0x9200 + len as u64);
            let slice32 = &data32[..len / size_of::<u32>()];
            let mut expected32 = [0_u64; 32];
            count32_safe(&mut expected32, slice32);
            assert_eq!(pospop32(slice32), expected32, "u32 len={len}");

            let data64 = random_u64((len / size_of::<u64>()) + 1, 0x9300 + len as u64);
            let slice64 = &data64[..len / size_of::<u64>()];
            let mut expected64 = [0_u64; 64];
            count64_safe(&mut expected64, slice64);
            assert_eq!(pospop64(slice64), expected64, "u64 len={len}");
        }
    }
}
