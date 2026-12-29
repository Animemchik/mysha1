pub(crate) mod constants;
#[cfg(feature = "inspect")]
mod inspect_rounds;
pub(crate) mod macroses;
#[cfg(all(target_arch = "x86_64", not(feature = "inspect")))]
mod x86_sha;

pub struct Sha1 {
    state: [u32; 5],
}

impl Sha1 {
    pub fn new() -> Self {
        Sha1 {
            state: constants::H,
        }
    }

    #[cfg_attr(feature = "inspect", unsafe(no_mangle))]
    #[cfg_attr(feature = "inspect", inline(never))]
    pub fn digest(&mut self, message: &[u8]) -> [u8; 20] {
        self.state = constants::H;
        let bits_len = (message.len() as u64) * 8;
        #[cfg(all(target_arch = "x86_64", not(feature = "inspect")))]
        let use_hardware = std::arch::is_x86_feature_detected!("sha")
            && std::arch::is_x86_feature_detected!("ssse3");
        #[cfg(not(all(target_arch = "x86_64", not(feature = "inspect"))))]
        let use_hardware = false;

        let mut iter = message.chunks_exact(64);
        while let Some(chunk) = iter.next() {
            self.process_chunk_with_backend(chunk, use_hardware);
        }

        let remainder = iter.remainder();
        let mut padding = [0u8; 128];
        padding[..remainder.len()].copy_from_slice(remainder);
        padding[remainder.len()] = 0x80;

        let padded_len = if remainder.len() < 56 { 64 } else { 128 };
        padding[padded_len - 8..padded_len].copy_from_slice(&bits_len.to_be_bytes());
        for chunk in padding[..padded_len].chunks_exact(64) {
            self.process_chunk_with_backend(chunk, use_hardware);
        }

        let mut result = [0u8; 20];
        for (i, &word) in self.state.iter().enumerate() {
            result[i * 4..i * 4 + 4].copy_from_slice(&word.to_be_bytes());
        }
        result
    }

    fn process_chunk_with_backend(&mut self, chunk: &[u8], use_hardware: bool) {
        #[cfg(all(target_arch = "x86_64", not(feature = "inspect")))]
        if use_hardware {
            let block: &[u8; 64] = chunk.try_into().expect("SHA-1 block must be 64 bytes");
            unsafe {
                x86_sha::compress(&mut self.state, block);
            }
            return;
        }

        let _ = use_hardware;
        self.process_chunk(chunk);
    }

    #[cfg_attr(feature = "inspect", unsafe(no_mangle))]
    #[cfg_attr(feature = "inspect", inline(never))]
    pub fn digest_hex(&mut self, message: &[u8]) -> String {
        const HEX: &[u8; 16] = b"0123456789abcdef";

        let digest = self.digest(message);
        let mut result = String::with_capacity(digest.len() * 2);
        for byte in digest {
            result.push(HEX[(byte >> 4) as usize] as char);
            result.push(HEX[(byte & 0x0f) as usize] as char);
        }
        result
    }

    #[cfg_attr(feature = "inspect", unsafe(no_mangle))]
    #[cfg_attr(feature = "inspect", inline(never))]
    fn process_chunk(&mut self, chunk: &[u8]) {
        let mut w = [0u32; 16];
        for i in 0..16 {
            w[i] = u32::from_be_bytes(chunk[i * 4..i * 4 + 4].try_into().unwrap());
        }

        let [mut a, mut b, mut c, mut d, mut e] = self.state;
        #[cfg(not(feature = "inspect"))]
        {
            let mut slot: usize;
            let mut temp: u32;

            crate::macroses::rounds!(
                f0, w, a, b, c, d, e, slot, temp;
                0, 1, 2, 3, 4, 5, 6, 7, 8, 9,
                10, 11, 12, 13, 14, 15, 16, 17, 18, 19,
            );
            crate::macroses::rounds!(
                f1, w, a, b, c, d, e, slot, temp;
                20, 21, 22, 23, 24, 25, 26, 27, 28, 29,
                30, 31, 32, 33, 34, 35, 36, 37, 38, 39,
            );
            crate::macroses::rounds!(
                f2, w, a, b, c, d, e, slot, temp;
                40, 41, 42, 43, 44, 45, 46, 47, 48, 49,
                50, 51, 52, 53, 54, 55, 56, 57, 58, 59,
            );
            crate::macroses::rounds!(
                f3, w, a, b, c, d, e, slot, temp;
                60, 61, 62, 63, 64, 65, 66, 67, 68, 69,
                70, 71, 72, 73, 74, 75, 76, 77, 78, 79,
            );
        }

        #[cfg(feature = "inspect")]
        {
            let mut state = [a, b, c, d, e];
            inspect_rounds::run(&mut w, &mut state);
            a = state[0];
            b = state[1];
            c = state[2];
            d = state[3];
            e = state[4];
        }

        self.state[0] = self.state[0].wrapping_add(a);
        self.state[1] = self.state[1].wrapping_add(b);
        self.state[2] = self.state[2].wrapping_add(c);
        self.state[3] = self.state[3].wrapping_add(d);
        self.state[4] = self.state[4].wrapping_add(e);
    }
}

impl Default for Sha1 {
    fn default() -> Self {
        Self::new()
    }
}
