use super::common::{decode_bytes_to_buf_internal, decode_str_to_buf_internal};
use super::{FromHexError, FromHexErrorKind};

/// Decode the given ASCII hex string and write the corresponding bytes to dst.
/// Returns a subslice of the bytes written into the provided buffer on success.
///
/// Accepts lower case, upper case, and mixed case hex characters a-f.
/// Strips leading "0x" if present.
///
/// Does not allocate or panic.
///
/// # Example
///
/// ```
/// use hexhex_impl::*;
/// let input = b"0x1234"; // or b"1234"
/// let mut output = [0u8; 4];
/// assert_eq!(decode_ascii_to_buf(input, &mut output).unwrap(), &[0x12, 0x34]);
/// assert_eq!(output, [0x12, 0x34, 0, 0]); // the rest of the buffer is unchanged
/// ```
pub fn decode_ascii_to_buf<'a>(
    hex: &[u8],
    dst: &'a mut [u8],
) -> Result<&'a mut [u8], FromHexError> {
    decode_bytes_to_buf_internal(hex, dst)
}

/// Like [`decode_ascii_to_buf`], but returns an error if not all of dst has been overwritten.
///
/// # Examples
///
/// ```
/// use hexhex_impl::*;
/// let input = b"0xc0ffee";
/// let mut output = [0u8; 3];
/// assert!(decode_ascii_to_buf_exact(input, &mut output).is_ok());
/// assert_eq!(output, [0xc0, 0xff, 0xee]);
/// ```
///
/// ```
/// use hexhex_impl::*;
/// let input = b"0xc0ffee";
/// let mut output = [0u8; 4];
/// assert!(decode_ascii_to_buf_exact(input, &mut output).is_err());
/// ```
pub fn decode_ascii_to_buf_exact(hex: &[u8], dst: &mut [u8]) -> Result<(), FromHexError> {
    let len = dst.len();
    let written = decode_bytes_to_buf_internal(hex, dst)?;
    if written.len() == len {
        Ok(())
    } else {
        Err(FromHexError {
            position: hex.len(),
            kind: FromHexErrorKind::Eof,
        })
    }
}

/// Decode the given hex string and write the corresponding bytes to dst.
/// Returns the number of bytes written to dst on success.
///
/// Accepts lower case, upper case, and mixed case hex characters a-f.
/// Strips `0x` prefix if present.
///
/// Does not allocate or panic.
///
/// # Example
///
/// ```
/// use hexhex_impl::*;
/// let input = "1234"; // or "0x1234"
/// let mut output = [0u8; 4];
/// assert_eq!(decode_to_buf(input, &mut output).unwrap(), &[0x12, 0x34]);
/// assert_eq!(output, [0x12, 0x34, 0, 0]); // the rest of the buffer is unchanged
/// ```
pub fn decode_to_buf<'a>(hex: &str, dst: &'a mut [u8]) -> Result<&'a mut [u8], FromHexError> {
    decode_str_to_buf_internal(hex, dst)
}

/// Like [`decode_to_buf`], but returns an error if not all of dst has been overwritten.
///
/// # Examples
///
/// ```
/// use hexhex_impl::*;
/// let input = "0xc0ffee";
/// let mut output = [0u8; 3];
/// assert!(decode_to_buf_exact(input, &mut output).is_ok());
/// assert_eq!(output, [0xc0, 0xff, 0xee]);
/// ```
///
/// ```
/// use hexhex_impl::*;
/// let input = "0xc0ffee";
/// let mut output = [0u8; 4];
/// assert!(decode_to_buf_exact(input, &mut output).is_err());
/// ```
pub fn decode_to_buf_exact(hex: &str, dst: &mut [u8]) -> Result<(), FromHexError> {
    let len = dst.len();
    let written = decode_str_to_buf_internal(hex, dst)?;
    if written.len() == len {
        Ok(())
    } else {
        Err(FromHexError {
            position: hex.len(),
            kind: FromHexErrorKind::Eof,
        })
    }
}
