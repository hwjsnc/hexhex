#![no_std]
#![forbid(unsafe_code)]
#![forbid(clippy::panic)]
#![forbid(clippy::unwrap_used)]
#![forbid(clippy::todo)]

#[cfg(feature = "std")]
extern crate std;

mod decode;
mod encode;

#[cfg(test)]
mod tests;

pub use decode::FromHexError;
pub use decode::buf::{
    decode_ascii_to_buf, decode_ascii_to_buf_exact, decode_to_buf, decode_to_buf_exact,
};

#[cfg(feature = "std")]
pub use decode::vec::{decode, decode_ascii};

pub use encode::{Case, DisplayOptions, Hex, hex};
