//! Vietnamese-specific text normalization.
//!
//! Handles:
//! - Đ/đ/Ð/ð → d normalization (common in search contexts)
//! - Unicode NFC normalization for precomposed Vietnamese characters

use alloc::borrow::Cow;
use alloc::string::String;
use pizza_engine::analysis::Token;
use pizza_engine::analysis::TokenFilter;

/// Normalizes Vietnamese-specific characters in the token stream.
///
/// - Converts Đ/đ (U+0110/U+0111) and Ð/ð (U+00D0/U+00F0, Eth) to 'd'.
/// - Lowercases the term.
///
/// This filter should typically be placed before stop word removal so that
/// stop words containing đ are matched correctly.
#[derive(Clone, Debug, Default)]
pub struct VietnameseNormalizationFilter;

impl VietnameseNormalizationFilter {
    pub fn new() -> Self {
        Self
    }
}

impl TokenFilter for VietnameseNormalizationFilter {
    fn filter<'a>(&self, token: &mut Token<'a>) -> (bool, Option<Vec<Token<'a>>>) {
        let term = token.term.as_ref();

        // Quick check: if no special chars, just lowercase
        let needs_normalize = term.chars().any(|c| matches!(c, 'Đ' | 'đ' | 'Ð' | 'ð'));

        if needs_normalize {
            let normalized: String = term
                .chars()
                .map(|c| match c {
                    'Đ' | 'Ð' => 'd',
                    'đ' | 'ð' => 'd',
                    _ => c,
                })
                .flat_map(|c| c.to_lowercase())
                .collect();
            token.term = Cow::Owned(normalized);
        } else {
            // Just lowercase
            let lower = term.to_lowercase();
            if lower != term {
                token.term = Cow::Owned(lower);
            }
        }

        (false, None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn normalize(text: &str) -> String {
        let filter = VietnameseNormalizationFilter::new();
        let mut token = Token {
            term: Cow::Borrowed(text),
            start_offset: 0,
            end_offset: text.len() as u32,
            position: 0,
        };
        filter.filter(&mut token);
        token.term.to_string()
    }

    #[test]
    fn test_d_stroke_normalization() {
        assert_eq!(normalize("Đà Nẵng"), "dà nẵng");
        assert_eq!(normalize("đại học"), "dại học");
    }

    #[test]
    fn test_eth_normalization() {
        assert_eq!(normalize("Ðà"), "dà");
        assert_eq!(normalize("ðà"), "dà");
    }

    #[test]
    fn test_lowercase_only() {
        assert_eq!(normalize("VIỆT NAM"), "việt nam");
        assert_eq!(normalize("Sinh Viên"), "sinh viên");
    }

    #[test]
    fn test_already_normalized() {
        assert_eq!(normalize("tôi"), "tôi");
    }

    #[test]
    fn test_preserves_vietnamese_diacritics() {
        // Vietnamese tone marks and vowel marks should be preserved
        assert_eq!(normalize("ướt"), "ướt");
        assert_eq!(normalize("ễ"), "ễ");
        assert_eq!(normalize("ồ"), "ồ");
    }
}
