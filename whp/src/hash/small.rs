// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! The checksums and the small non-cryptographic hashes: Adler-32 (RFC 1950), the three CRC-32s,
//! FNV-1 and FNV-1a at 32 and 64 bits, and Jenkins' one-at-a-time.

/// A CRC-32 table: `reflected` for the least significant bit first.
const fn crc_table(poly: u32, reflected: bool) -> [u32; 256] {
    let mut t = [0u32; 256];
    let mut i = 0;
    while i < 256 {
        let mut c;
        let mut k = 0;
        if reflected {
            c = i as u32;
            while k < 8 {
                c = if c & 1 == 1 { (c >> 1) ^ poly } else { c >> 1 };
                k += 1;
            }
        } else {
            c = (i as u32) << 24;
            while k < 8 {
                c = if c & 0x8000_0000 != 0 {
                    (c << 1) ^ poly
                } else {
                    c << 1
                };
                k += 1;
            }
        }
        t[i] = c;
        i += 1;
    }
    t
}

/// `crc32`: the CRC of bzip2, most significant bit first.
static CRC32: [u32; 256] = crc_table(0x04C1_1DB7, false);
/// `crc32b`: the CRC of zlib and PNG.
static CRC32B: [u32; 256] = crc_table(0xEDB8_8320, true);
/// `crc32c`: Castagnoli's.
static CRC32C: [u32; 256] = crc_table(0x82F6_3B78, true);

const FNV32_OFFSET: u32 = 0x811C_9DC5;
const FNV32_PRIME: u32 = 0x0100_0193;
const FNV64_OFFSET: u64 = 0xCBF2_9CE4_8422_2325;
const FNV64_PRIME: u64 = 0x0000_0100_0000_01B3;

const ADLER_MOD: u32 = 65521;

#[derive(Clone)]
pub(super) enum Small {
    Adler32(u32, u32),
    Crc32(u32),
    Crc32b(u32),
    Crc32c(u32),
    Fnv132(u32),
    Fnv1a32(u32),
    Fnv164(u64),
    Fnv1a64(u64),
    Joaat(u32),
}

impl Small {
    pub(super) fn adler32() -> Small {
        Small::Adler32(1, 0)
    }
    pub(super) fn crc32() -> Small {
        Small::Crc32(!0)
    }
    pub(super) fn crc32b() -> Small {
        Small::Crc32b(!0)
    }
    pub(super) fn crc32c() -> Small {
        Small::Crc32c(!0)
    }
    pub(super) fn fnv132() -> Small {
        Small::Fnv132(FNV32_OFFSET)
    }
    pub(super) fn fnv1a32() -> Small {
        Small::Fnv1a32(FNV32_OFFSET)
    }
    pub(super) fn fnv164() -> Small {
        Small::Fnv164(FNV64_OFFSET)
    }
    pub(super) fn fnv1a64() -> Small {
        Small::Fnv1a64(FNV64_OFFSET)
    }
    pub(super) fn joaat() -> Small {
        Small::Joaat(0)
    }

    /// The one word PHP's `HashContext` serializes: Adler-32's two sums packed as one.
    pub(super) fn kept(&self) -> u64 {
        match *self {
            Small::Adler32(a, b) => u64::from((b << 16) | (a & 0xffff)),
            Small::Crc32(c)
            | Small::Crc32b(c)
            | Small::Crc32c(c)
            | Small::Fnv132(c)
            | Small::Fnv1a32(c)
            | Small::Joaat(c) => u64::from(c),
            Small::Fnv164(h) | Small::Fnv1a64(h) => h,
        }
    }

    /// The same algorithm holding the word [`Small::kept`] gives.
    pub(super) fn restored(&self, w: u64) -> Small {
        let w32 = w as u32;
        match self {
            Small::Adler32(..) => Small::Adler32(w32 & 0xffff, w32 >> 16),
            Small::Crc32(_) => Small::Crc32(w32),
            Small::Crc32b(_) => Small::Crc32b(w32),
            Small::Crc32c(_) => Small::Crc32c(w32),
            Small::Fnv132(_) => Small::Fnv132(w32),
            Small::Fnv1a32(_) => Small::Fnv1a32(w32),
            Small::Joaat(_) => Small::Joaat(w32),
            Small::Fnv164(_) => Small::Fnv164(w),
            Small::Fnv1a64(_) => Small::Fnv1a64(w),
        }
    }

    pub(super) fn update(&mut self, data: &[u8]) {
        match self {
            Small::Adler32(a, b) => {
                for chunk in data.chunks(5552) {
                    for &x in chunk {
                        *a += u32::from(x);
                        *b += *a;
                    }
                    *a %= ADLER_MOD;
                    *b %= ADLER_MOD;
                }
            }
            Small::Crc32(c) => {
                for &x in data {
                    *c = (*c << 8) ^ CRC32[((*c >> 24) ^ u32::from(x)) as usize];
                }
            }
            Small::Crc32b(c) => {
                for &x in data {
                    *c = (*c >> 8) ^ CRC32B[((*c ^ u32::from(x)) & 0xFF) as usize];
                }
            }
            Small::Crc32c(c) => {
                for &x in data {
                    *c = (*c >> 8) ^ CRC32C[((*c ^ u32::from(x)) & 0xFF) as usize];
                }
            }
            Small::Fnv132(h) => {
                for &x in data {
                    *h = h.wrapping_mul(FNV32_PRIME) ^ u32::from(x);
                }
            }
            Small::Fnv1a32(h) => {
                for &x in data {
                    *h = (*h ^ u32::from(x)).wrapping_mul(FNV32_PRIME);
                }
            }
            Small::Fnv164(h) => {
                for &x in data {
                    *h = h.wrapping_mul(FNV64_PRIME) ^ u64::from(x);
                }
            }
            Small::Fnv1a64(h) => {
                for &x in data {
                    *h = (*h ^ u64::from(x)).wrapping_mul(FNV64_PRIME);
                }
            }
            Small::Joaat(h) => {
                for &x in data {
                    *h = h.wrapping_add(u32::from(x));
                    *h = h.wrapping_add(*h << 10);
                    *h ^= *h >> 6;
                }
            }
        }
    }

    pub(super) fn finish(self) -> Vec<u8> {
        match self {
            Small::Adler32(a, b) => ((b << 16) | a).to_be_bytes().to_vec(),
            Small::Crc32(c) => (!c).to_le_bytes().to_vec(),
            Small::Crc32b(c) | Small::Crc32c(c) => (!c).to_be_bytes().to_vec(),
            Small::Fnv132(h) | Small::Fnv1a32(h) => h.to_be_bytes().to_vec(),
            Small::Fnv164(h) | Small::Fnv1a64(h) => h.to_be_bytes().to_vec(),
            Small::Joaat(mut h) => {
                h = h.wrapping_add(h << 3);
                h ^= h >> 11;
                h = h.wrapping_add(h << 15);
                h.to_be_bytes().to_vec()
            }
        }
    }
}
