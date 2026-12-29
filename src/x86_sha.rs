use core::arch::x86_64::*;

macro_rules! four_rounds {
    ($input:ident, $output:ident, $words:ident, $imm:literal) => {
        $output = _mm_sha1rnds4_epu32($input, _mm_sha1nexte_epu32($output, $words), $imm);
    };
}

macro_rules! scheduled_rounds {
    ($input:ident, $output:ident, $new:ident, $w0:ident, $w1:ident, $w2:ident, $w3:ident, $imm:literal) => {{
        $new = _mm_sha1msg2_epu32(_mm_xor_si128(_mm_sha1msg1_epu32($w0, $w1), $w2), $w3);
        four_rounds!($input, $output, $new, $imm);
    }};
}

#[target_feature(enable = "sha,ssse3")]
pub(crate) unsafe fn compress(state: &mut [u32; 5], block: &[u8; 64]) {
    unsafe {
        let byte_order = _mm_set_epi64x(0x0001_0203_0405_0607, 0x0809_0a0b_0c0d_0e0f_u64 as i64);
        let state_e = _mm_set_epi32(state[4] as i32, 0, 0, 0);
        let mut state_abcd = _mm_shuffle_epi32(_mm_loadu_si128(state.as_ptr().cast()), 0b0001_1011);

        let block_ptr = block.as_ptr();
        let mut w0 = _mm_shuffle_epi8(_mm_loadu_si128(block_ptr.cast()), byte_order);
        let mut w1 = _mm_shuffle_epi8(_mm_loadu_si128(block_ptr.add(16).cast()), byte_order);
        let mut w2 = _mm_shuffle_epi8(_mm_loadu_si128(block_ptr.add(32).cast()), byte_order);
        let mut w3 = _mm_shuffle_epi8(_mm_loadu_si128(block_ptr.add(48).cast()), byte_order);
        let mut w4;

        let mut h0 = state_abcd;
        let mut h1 = _mm_add_epi32(state_e, w0);

        h1 = _mm_sha1rnds4_epu32(h0, h1, 0);
        four_rounds!(h1, h0, w1, 0);
        four_rounds!(h0, h1, w2, 0);
        four_rounds!(h1, h0, w3, 0);
        scheduled_rounds!(h0, h1, w4, w0, w1, w2, w3, 0);

        scheduled_rounds!(h1, h0, w0, w1, w2, w3, w4, 1);
        scheduled_rounds!(h0, h1, w1, w2, w3, w4, w0, 1);
        scheduled_rounds!(h1, h0, w2, w3, w4, w0, w1, 1);
        scheduled_rounds!(h0, h1, w3, w4, w0, w1, w2, 1);
        scheduled_rounds!(h1, h0, w4, w0, w1, w2, w3, 1);

        scheduled_rounds!(h0, h1, w0, w1, w2, w3, w4, 2);
        scheduled_rounds!(h1, h0, w1, w2, w3, w4, w0, 2);
        scheduled_rounds!(h0, h1, w2, w3, w4, w0, w1, 2);
        scheduled_rounds!(h1, h0, w3, w4, w0, w1, w2, 2);
        scheduled_rounds!(h0, h1, w4, w0, w1, w2, w3, 2);

        scheduled_rounds!(h1, h0, w0, w1, w2, w3, w4, 3);
        scheduled_rounds!(h0, h1, w1, w2, w3, w4, w0, 3);
        scheduled_rounds!(h1, h0, w2, w3, w4, w0, w1, 3);
        scheduled_rounds!(h0, h1, w3, w4, w0, w1, w2, 3);
        scheduled_rounds!(h1, h0, w4, w0, w1, w2, w3, 3);

        state_abcd = _mm_add_epi32(state_abcd, h0);
        let state_e = _mm_sha1nexte_epu32(h1, state_e);
        let state_abcd = _mm_shuffle_epi32(state_abcd, 0b0001_1011);

        _mm_storeu_si128(state.as_mut_ptr().cast(), state_abcd);
        let mut e_lanes = [0u32; 4];
        _mm_storeu_si128(e_lanes.as_mut_ptr().cast(), state_e);
        state[4] = e_lanes[3];
    }
}
