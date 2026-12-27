use anyhow::{bail, Result};
use encoding_rs::{Encoding, WINDOWS_1252};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecodedText {
    pub content: String,
    /// True if the encoding could not be determined and Windows-1252 was assumed.
    pub encoding_guessed: bool,
}

/// Decodes UTF-8, UTF-16 with a byte order mark, or (as a fallback) Windows-1252.
pub fn decode_text(bytes: &[u8]) -> Result<DecodedText> {
    if let Some((encoding, bom_length)) = Encoding::for_bom(bytes) {
        let Some(content) =
            encoding.decode_without_bom_handling_and_without_replacement(&bytes[bom_length..])
        else {
            bail!("File is not valid {} text", encoding.name());
        };

        return Ok(DecodedText {
            content: content.into_owned(),
            encoding_guessed: false,
        });
    }

    if bytes.contains(&0) {
        bail!("File looks like binary data, not text");
    }

    if let Ok(content) = std::str::from_utf8(bytes) {
        return Ok(DecodedText {
            content: content.to_string(),
            encoding_guessed: false,
        });
    }

    let (content, _) = WINDOWS_1252.decode_without_bom_handling(bytes);

    Ok(DecodedText {
        content: content.into_owned(),
        encoding_guessed: true,
    })
}

#[cfg(test)]
mod tests {
    use super::decode_text;

    #[test]
    fn decodes_utf8() {
        let decoded = decode_text("Grüße 👋".as_bytes()).unwrap();

        assert_eq!(decoded.content, "Grüße 👋");
        assert!(!decoded.encoding_guessed);
    }

    #[test]
    fn removes_the_utf8_byte_order_mark() {
        let decoded = decode_text(b"\xEF\xBB\xBFhello").unwrap();

        assert_eq!(decoded.content, "hello");
    }

    #[test]
    fn decodes_utf16_in_both_byte_orders() {
        let text = "Grüße 👋";
        let mut little_endian = vec![0xFF, 0xFE];
        little_endian.extend(text.encode_utf16().flat_map(u16::to_le_bytes));
        let mut big_endian = vec![0xFE, 0xFF];
        big_endian.extend(text.encode_utf16().flat_map(u16::to_be_bytes));

        assert_eq!(decode_text(&little_endian).unwrap().content, text);
        assert_eq!(decode_text(&big_endian).unwrap().content, text);
    }

    #[test]
    fn falls_back_to_windows_1252() {
        let decoded = decode_text(b"Gr\xFC\xDFe \x80 5").unwrap();

        assert_eq!(decoded.content, "Grüße € 5");
        assert!(decoded.encoding_guessed);
    }

    #[test]
    fn rejects_binary_data_and_broken_utf16() {
        assert!(decode_text(b"PNG\x00\x01\x02").is_err());
        assert!(decode_text(b"\xFF\xFEa").is_err());
    }

    #[test]
    fn decodes_an_empty_file() {
        assert_eq!(decode_text(b"").unwrap().content, "");
    }
}
