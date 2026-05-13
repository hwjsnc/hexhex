use super::{FromHexError, FromHexErrorKind};

impl core::fmt::Display for FromHexErrorKind {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        match self {
            FromHexErrorKind::UnexpectedCharacter(c) => write!(f, "unexpected character {c}"),
            FromHexErrorKind::UnexpectedByte(b) => write!(f, "unexpected byte 0x{b:02x}"),
            FromHexErrorKind::Eof => write!(f, "unexpected end of input"),
            FromHexErrorKind::OutputBufferTooShort => write!(f, "output buffer is too short"),
        }
    }
}

impl core::fmt::Display for FromHexError {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(
            f,
            "error converting from hex: {} at position {}",
            self.kind, self.position
        )
    }
}

#[cfg(feature = "std")]
impl std::error::Error for FromHexError {}

fn get_hex_value_from_ascii_char(c: u8, position: usize) -> Result<u8, FromHexError> {
    match c {
        b'0'..=b'9' => Ok(c - b'0'),
        b'a'..=b'f' => Ok(c - b'a' + 10),
        b'A'..=b'F' => Ok(c - b'A' + 10),
        _ => Err(FromHexError {
            position,
            kind: FromHexErrorKind::UnexpectedByte(c),
        }),
    }
}

fn get_hex_value_from_char(c: char, position: usize) -> Result<u8, FromHexError> {
    if c.is_ascii()
        && let Ok(v) = get_hex_value_from_ascii_char(u32::from(c) as u8, position)
    {
        Ok(v)
    } else {
        Err(FromHexError {
            position,
            kind: FromHexErrorKind::UnexpectedCharacter(c),
        })
    }
}

fn decode_bytes_to_buf_internal_no_prefix<'a>(
    hex: &[u8],
    dst: &'a mut [u8],
) -> Result<&'a mut [u8], FromHexError> {
    let mut written = 0;
    let mut position: usize = 0;
    loop {
        let high = match hex.get(position) {
            None => break,
            Some(b) => get_hex_value_from_ascii_char(*b, position)?,
        };
        position += 1;
        let Some(target) = dst.get_mut(written) else {
            return Err(FromHexError {
                position,
                kind: FromHexErrorKind::OutputBufferTooShort,
            });
        };
        let low = match hex.get(position) {
            None => {
                return Err(FromHexError {
                    position,
                    kind: FromHexErrorKind::Eof,
                });
            }
            Some(b) => get_hex_value_from_ascii_char(*b, position)?,
        };
        position += 1;
        *target = low | (high << 4);
        written += 1;
    }
    Ok(&mut dst[..written])
}

fn decode_str_to_buf_internal_no_prefix<'a>(
    hex: &str,
    dst: &'a mut [u8],
) -> Result<&'a mut [u8], FromHexError> {
    let mut written = 0;
    let mut chars = hex.char_indices();
    loop {
        let (position, high) = match chars.next() {
            None => break,
            Some((i, c)) => (i, get_hex_value_from_char(c, i)?),
        };
        let Some(target) = dst.get_mut(written) else {
            return Err(FromHexError {
                position,
                kind: FromHexErrorKind::OutputBufferTooShort,
            });
        };
        let low = match chars.next() {
            None => {
                return Err(FromHexError {
                    position,
                    kind: FromHexErrorKind::Eof,
                });
            }
            Some((i, c)) => get_hex_value_from_char(c, i)?,
        };
        *target = low | (high << 4);
        written += 1;
    }
    Ok(&mut dst[..written])
}

pub fn decode_bytes_to_buf_internal<'a>(
    hex: &[u8],
    dst: &'a mut [u8],
) -> Result<&'a mut [u8], FromHexError> {
    match hex.strip_prefix(b"0x") {
        Some(suffix) => decode_bytes_to_buf_internal_no_prefix(suffix, dst).map_err(
            |FromHexError { position, kind }| FromHexError {
                position: position + 2,
                kind,
            },
        ),
        None => decode_bytes_to_buf_internal_no_prefix(hex, dst),
    }
}

pub fn decode_str_to_buf_internal<'a>(
    hex: &str,
    dst: &'a mut [u8],
) -> Result<&'a mut [u8], FromHexError> {
    match hex.strip_prefix("0x") {
        Some(suffix) => decode_str_to_buf_internal_no_prefix(suffix, dst).map_err(
            |FromHexError { position, kind }| FromHexError {
                position: position + 2,
                kind,
            },
        ),
        None => decode_str_to_buf_internal_no_prefix(hex, dst),
    }
}

#[cfg(feature = "std")]
pub fn has_0x_prefix(hex: &str) -> bool {
    hex.starts_with("0x")
}

#[cfg(feature = "std")]
pub fn has_0x_prefix_ascii(buf: &[u8]) -> bool {
    buf.starts_with(b"0x")
}
