use std::fs::File;
use std::io::{self, Read};

const PNG_SIGNATURE: [u8; 8] = [
    0x89, b'P', b'N', b'G',
    0x0D, 0x0A, 0x1A, 0x0A,
];

pub struct Png {
    pub file: File,
}

impl Png {
    pub fn is_valid_png(&mut self) -> io::Result<bool> {
        let mut first_bytes = [0u8; 8];
        self.file.read_exact(&mut first_bytes)?;

        Ok(first_bytes == PNG_SIGNATURE)

    }
}
