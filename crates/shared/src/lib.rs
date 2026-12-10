pub mod csv_import;
pub mod models;
pub mod validation;

pub use csv_import::*;
pub use models::*;
pub use validation::*;

/// Encode komponen URI sesuai RFC 3986 (hanya karakter unreserved `A-Z a-z 0-9 - _ . ~` dibiarkan mentah).
pub fn encode_uri_component(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for b in raw.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char);
            }
            _ => out.push_str(&format!("%{:02X}", b)),
        }
    }
    out
}

/// Escape karakter metakarakter PostgreSQL LIKE/ILIKE (`\`, `%`, `_`) menggunakan backslash `\`.
pub fn escape_like_pattern(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for ch in raw.chars() {
        match ch {
            '\\' | '%' | '_' => {
                out.push('\\');
                out.push(ch);
            }
            _ => out.push(ch),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_encode_uri_component() {
        assert_eq!(encode_uri_component("abc-123_X.y~"), "abc-123_X.y~");
        assert_eq!(
            encode_uri_component("a+b c&d=e/f?g"),
            "a%2Bb%20c%26d%3De%2Ff%3Fg"
        );
    }

    #[test]
    fn test_escape_like_pattern() {
        assert_eq!(escape_like_pattern("teknik"), "teknik");
        assert_eq!(escape_like_pattern(r"100%_a\b"), r"100\%\_a\\b");
    }
}
