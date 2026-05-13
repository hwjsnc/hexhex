/// Represents an error encountered while decoding a hex string
#[derive(Debug, Clone, Copy)]
pub struct FromHexError {
    position: usize,
    kind: FromHexErrorKind,
}

#[derive(Debug, Clone, Copy)]
pub enum FromHexErrorKind {
    UnexpectedCharacter(char),
    UnexpectedByte(u8),
    Eof,
    OutputBufferTooShort,
}

impl FromHexError {
    /// The position in the input string where the error occurred
    pub fn position(&self) -> usize {
        self.position
    }

    pub fn kind(&self) -> FromHexErrorKind {
        self.kind
    }
}

mod common;

pub mod buf;

#[cfg(feature = "std")]
pub mod vec;
