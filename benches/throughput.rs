#![feature(test)]

extern crate test;

use core::mem::size_of;
use std::hint::black_box;
use test::Bencher;
use vectopop::{pospop8, pospop16, pospop32, pospop64};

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

fn random_u8(len: usize, seed: u64) -> Vec<u8> {
    let mut rng = XorShift64(seed);
    let mut out = vec![0_u8; len];
    for item in &mut out {
        *item = rng.next_u64() as u8;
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

macro_rules! define_baselines {
    ($single:ident, $multi:ident, $mask:ident, $ty:ty, $bits:expr) => {
        fn $single(input: &[$ty]) -> [u64; $bits] {
            let mut out = [0_u64; $bits];
            for &value in input {
                let word = value as u64;
                let mut bit = 0;
                while bit < $bits {
                    out[bit] += (word >> bit) & 1;
                    bit += 1;
                }
            }
            out
        }

        fn $multi(input: &[$ty]) -> [u64; $bits] {
            let mut out = [0_u64; $bits];
            let mut bit = 0;
            while bit < $bits {
                let mut sum = 0_u64;
                for &value in input {
                    sum += ((value as u64) >> bit) & 1;
                }
                out[bit] = sum;
                bit += 1;
            }
            out
        }

        fn $mask(input: &[$ty]) -> [u64; $bits] {
            let mut out = [0_u64; $bits];
            for chunk in input.chunks(64) {
                let mut bit = 0;
                while bit < $bits {
                    let mut mask = 0_u64;
                    for (lane, &value) in chunk.iter().enumerate() {
                        mask |= (((value as u64) >> bit) & 1) << lane;
                    }
                    out[bit] += u64::from(mask.count_ones());
                    bit += 1;
                }
            }
            out
        }
    };
}

define_baselines!(single_pass_u8, multi_pass_u8, mask_popcnt_u8, u8, 8);
define_baselines!(single_pass_u16, multi_pass_u16, mask_popcnt_u16, u16, 16);
define_baselines!(single_pass_u32, multi_pass_u32, mask_popcnt_u32, u32, 32);
define_baselines!(single_pass_u64, multi_pass_u64, mask_popcnt_u64, u64, 64);

macro_rules! benchmark_case {
    (
        $module:ident,
        $ty:ty,
        $bits:expr,
        $gen:ident,
        $len:expr,
        $seed:expr,
        $vect:ident,
        $single:ident,
        $multi:ident,
        $mask:ident
    ) => {
        mod $module {
            use super::*;

            fn input() -> Vec<$ty> {
                $gen($len, $seed)
            }

            fn reference(data: &[$ty]) -> [u64; $bits] {
                $single(data)
            }

            #[bench]
            fn vectopop(b: &mut Bencher) {
                let data = input();
                let reference = reference(&data);
                assert_eq!($multi(&data), reference);
                assert_eq!($mask(&data), reference);
                assert_eq!($vect(&data), reference);

                b.bytes = ($len * size_of::<$ty>()) as u64;
                b.iter(|| black_box($vect(black_box(&data))));
            }

            #[bench]
            fn scalar_single_pass(b: &mut Bencher) {
                let data = input();
                let reference = reference(&data);
                assert_eq!($single(&data), reference);

                b.bytes = ($len * size_of::<$ty>()) as u64;
                b.iter(|| black_box($single(black_box(&data))));
            }

            #[bench]
            fn scalar_multi_pass(b: &mut Bencher) {
                let data = input();
                let reference = reference(&data);
                assert_eq!($multi(&data), reference);

                b.bytes = ($len * size_of::<$ty>()) as u64;
                b.iter(|| black_box($multi(black_box(&data))));
            }

            #[bench]
            fn std_mask_popcnt(b: &mut Bencher) {
                let data = input();
                let reference = reference(&data);
                assert_eq!($mask(&data), reference);

                b.bytes = ($len * size_of::<$ty>()) as u64;
                b.iter(|| black_box($mask(black_box(&data))));
            }
        }
    };
}

benchmark_case!(
    u8_4k,
    u8,
    8,
    random_u8,
    4 * 1024,
    0x100,
    pospop8,
    single_pass_u8,
    multi_pass_u8,
    mask_popcnt_u8
);
benchmark_case!(
    u8_1m,
    u8,
    8,
    random_u8,
    1 << 20,
    0x101,
    pospop8,
    single_pass_u8,
    multi_pass_u8,
    mask_popcnt_u8
);

benchmark_case!(
    u16_4k,
    u16,
    16,
    random_u16,
    2 * 1024,
    0x200,
    pospop16,
    single_pass_u16,
    multi_pass_u16,
    mask_popcnt_u16
);
benchmark_case!(
    u16_1m,
    u16,
    16,
    random_u16,
    1 << 19,
    0x201,
    pospop16,
    single_pass_u16,
    multi_pass_u16,
    mask_popcnt_u16
);

benchmark_case!(
    u32_4k,
    u32,
    32,
    random_u32,
    1024,
    0x300,
    pospop32,
    single_pass_u32,
    multi_pass_u32,
    mask_popcnt_u32
);
benchmark_case!(
    u32_1m,
    u32,
    32,
    random_u32,
    1 << 18,
    0x301,
    pospop32,
    single_pass_u32,
    multi_pass_u32,
    mask_popcnt_u32
);

benchmark_case!(
    u64_4k,
    u64,
    64,
    random_u64,
    512,
    0x400,
    pospop64,
    single_pass_u64,
    multi_pass_u64,
    mask_popcnt_u64
);
benchmark_case!(
    u64_1m,
    u64,
    64,
    random_u64,
    1 << 17,
    0x401,
    pospop64,
    single_pass_u64,
    multi_pass_u64,
    mask_popcnt_u64
);

macro_rules! threshold_case {
    (
        $module:ident,
        $ty:ty,
        $bits:expr,
        $gen:ident,
        $len:expr,
        $seed:expr,
        $vect:ident,
        $single:ident
    ) => {
        mod $module {
            use super::*;

            #[bench]
            fn aligned(b: &mut Bencher) {
                let data = $gen($len, $seed);
                let reference = $single(&data);
                assert_eq!($vect(&data), reference);

                b.bytes = ($len * size_of::<$ty>()) as u64;
                b.iter(|| black_box($vect(black_box(&data))));
            }
        }
    };
}

threshold_case!(
    u8_threshold_64b,
    u8,
    8,
    random_u8,
    64,
    0xa000,
    pospop8,
    single_pass_u8
);
threshold_case!(
    u8_threshold_96b,
    u8,
    8,
    random_u8,
    96,
    0xa001,
    pospop8,
    single_pass_u8
);
threshold_case!(
    u8_threshold_112b,
    u8,
    8,
    random_u8,
    112,
    0xa002,
    pospop8,
    single_pass_u8
);
threshold_case!(
    u8_threshold_120b,
    u8,
    8,
    random_u8,
    120,
    0xa003,
    pospop8,
    single_pass_u8
);
threshold_case!(
    u8_threshold_128b,
    u8,
    8,
    random_u8,
    128,
    0xa004,
    pospop8,
    single_pass_u8
);
threshold_case!(
    u8_threshold_160b,
    u8,
    8,
    random_u8,
    160,
    0xa005,
    pospop8,
    single_pass_u8
);
threshold_case!(
    u8_threshold_192b,
    u8,
    8,
    random_u8,
    192,
    0xa006,
    pospop8,
    single_pass_u8
);
threshold_case!(
    u8_threshold_256b,
    u8,
    8,
    random_u8,
    256,
    0xa007,
    pospop8,
    single_pass_u8
);

threshold_case!(
    u16_threshold_64b,
    u16,
    16,
    random_u16,
    32,
    0xa100,
    pospop16,
    single_pass_u16
);
threshold_case!(
    u16_threshold_96b,
    u16,
    16,
    random_u16,
    48,
    0xa101,
    pospop16,
    single_pass_u16
);
threshold_case!(
    u16_threshold_112b,
    u16,
    16,
    random_u16,
    56,
    0xa102,
    pospop16,
    single_pass_u16
);
threshold_case!(
    u16_threshold_120b,
    u16,
    16,
    random_u16,
    60,
    0xa103,
    pospop16,
    single_pass_u16
);
threshold_case!(
    u16_threshold_128b,
    u16,
    16,
    random_u16,
    64,
    0xa104,
    pospop16,
    single_pass_u16
);
threshold_case!(
    u16_threshold_160b,
    u16,
    16,
    random_u16,
    80,
    0xa105,
    pospop16,
    single_pass_u16
);
threshold_case!(
    u16_threshold_192b,
    u16,
    16,
    random_u16,
    96,
    0xa106,
    pospop16,
    single_pass_u16
);
threshold_case!(
    u16_threshold_256b,
    u16,
    16,
    random_u16,
    128,
    0xa107,
    pospop16,
    single_pass_u16
);

threshold_case!(
    u32_threshold_64b,
    u32,
    32,
    random_u32,
    16,
    0xa200,
    pospop32,
    single_pass_u32
);
threshold_case!(
    u32_threshold_96b,
    u32,
    32,
    random_u32,
    24,
    0xa201,
    pospop32,
    single_pass_u32
);
threshold_case!(
    u32_threshold_112b,
    u32,
    32,
    random_u32,
    28,
    0xa202,
    pospop32,
    single_pass_u32
);
threshold_case!(
    u32_threshold_120b,
    u32,
    32,
    random_u32,
    30,
    0xa203,
    pospop32,
    single_pass_u32
);
threshold_case!(
    u32_threshold_128b,
    u32,
    32,
    random_u32,
    32,
    0xa204,
    pospop32,
    single_pass_u32
);
threshold_case!(
    u32_threshold_160b,
    u32,
    32,
    random_u32,
    40,
    0xa205,
    pospop32,
    single_pass_u32
);
threshold_case!(
    u32_threshold_192b,
    u32,
    32,
    random_u32,
    48,
    0xa206,
    pospop32,
    single_pass_u32
);
threshold_case!(
    u32_threshold_256b,
    u32,
    32,
    random_u32,
    64,
    0xa207,
    pospop32,
    single_pass_u32
);

threshold_case!(
    u64_threshold_64b,
    u64,
    64,
    random_u64,
    8,
    0xa300,
    pospop64,
    single_pass_u64
);
threshold_case!(
    u64_threshold_96b,
    u64,
    64,
    random_u64,
    12,
    0xa301,
    pospop64,
    single_pass_u64
);
threshold_case!(
    u64_threshold_112b,
    u64,
    64,
    random_u64,
    14,
    0xa302,
    pospop64,
    single_pass_u64
);
threshold_case!(
    u64_threshold_120b,
    u64,
    64,
    random_u64,
    15,
    0xa303,
    pospop64,
    single_pass_u64
);
threshold_case!(
    u64_threshold_128b,
    u64,
    64,
    random_u64,
    16,
    0xa304,
    pospop64,
    single_pass_u64
);
threshold_case!(
    u64_threshold_160b,
    u64,
    64,
    random_u64,
    20,
    0xa305,
    pospop64,
    single_pass_u64
);
threshold_case!(
    u64_threshold_192b,
    u64,
    64,
    random_u64,
    24,
    0xa306,
    pospop64,
    single_pass_u64
);
threshold_case!(
    u64_threshold_256b,
    u64,
    64,
    random_u64,
    32,
    0xa307,
    pospop64,
    single_pass_u64
);
