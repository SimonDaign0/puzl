pub trait Mask {
    fn mask(&self, pattern: u8) -> u32;
}

impl Mask for str {
    fn mask(&self, pattern: u8) -> u32 {
        self.bytes().enumerate().fold(
            0_u32,
            |mask, (i, b)| {
                if b == pattern { mask | 1 << i } else { mask }
            },
        )
    }
}

pub trait BitIndex {
    fn bit_is_one(&self, idx: u8) -> bool;
}

impl BitIndex for u32 {
    fn bit_is_one(&self, idx: u8) -> bool {
        self & 1 << idx == 1
    }
}
