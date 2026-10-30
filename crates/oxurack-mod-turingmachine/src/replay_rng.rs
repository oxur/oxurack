//! Version-pinned seed expansion and named portable random stream for Mk2-v1.

use rand::RngExt;
use rand::SeedableRng;
use rand::rngs::Xoshiro256PlusPlus;

#[derive(Debug, Clone)]
pub(crate) struct ReplayRng(Xoshiro256PlusPlus);

impl ReplayRng {
    pub(crate) fn from_seed(seed: u64) -> Self {
        const PHI: u64 = 0x9e37_79b9_7f4a_7c15;
        let mut state = seed;
        let mut bytes = [0_u8; 32];
        let (chunks, remainder) = bytes.as_chunks_mut::<8>();
        debug_assert!(remainder.is_empty());
        for chunk in chunks {
            state = state.wrapping_add(PHI);
            let mut z = state;
            z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
            z ^= z >> 31;
            chunk.copy_from_slice(&z.to_le_bytes());
        }
        Self(Xoshiro256PlusPlus::from_seed(bytes))
    }

    pub(crate) fn next_u64(&mut self) -> u64 {
        self.0.random::<u64>()
    }
}

#[cfg(test)]
mod tests {
    use super::ReplayRng;

    #[test]
    fn splitmix_seed_expansion_and_xoshiro_stream_match_frozen_vectors() {
        let vectors: [(u64, [u64; 9]); 3] = [
            (
                0,
                [
                    0x5317_5d61_490b_23df,
                    0x61da_6f3d_c380_d507,
                    0x5c0f_df91_ec9a_7bfc,
                    0x02ee_bf8c_3bbe_5e1a,
                    0x7eca_04eb_af4a_5eea,
                    0x0543_c377_57f0_8d9a,
                    0xdb74_90c7_5ab5_026e,
                    0xd873_43e6_464b_c959,
                    0x4b7d_a0a0_2389_f0ff,
                ],
            ),
            (
                42,
                [
                    0xd076_4d4f_4476_689f,
                    0x519e_4174_576f_3791,
                    0xfbe0_7cfb_0c24_ed8c,
                    0xb37d_9f60_0cd8_35b8,
                    0xcb23_1c38_7484_6a73,
                    0x968d_9f00_4e50_de7d,
                    0x2017_18ff_221a_3556,
                    0x9ae9_4e07_0ed8_cb46,
                    0x352c_f3da_f095_ccc7,
                ],
            ),
            (
                u64::MAX,
                [
                    0x56cc_f8ce_948e_27b2,
                    0xe685_8843_2e5a_5b90,
                    0xe3e9_b5a4_8119_ca8b,
                    0x460f_1949_5532_ae73,
                    0xa7d6_2040_ea92_63e1,
                    0x66f1_fb2a_c940_2c14,
                    0xe243_b47d_e8a7_3f68,
                    0x7c93_fdab_4c7b_3dff,
                    0xa285_b65e_8008_0825,
                ],
            ),
        ];
        for (seed, expected) in vectors {
            let mut rng = ReplayRng::from_seed(seed);
            for value in expected {
                assert_eq!(rng.next_u64(), value, "seed={seed}");
            }
        }
    }
}
