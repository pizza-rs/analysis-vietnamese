//! Vietnamese compound-word-aware tokenizer.
//!
//! Uses forward maximum matching against the embedded dictionary to detect
//! multi-syllable compound words. Syllables that don't form compounds are
//! emitted individually.
//!
//! ## Algorithm
//!
//! 1. Split input into syllable spans (whitespace-delimited).
//! 2. Starting from the first unprocessed syllable, try matching the longest
//!    possible sequence (up to [`MAX_COMPOUND_LEN`] syllables) against the
//!    dictionary.
//! 3. If a match is found, emit a single token spanning all matched syllables.
//! 4. If no match, emit the single syllable as a token.
//! 5. Advance past the consumed syllables and repeat.
//!
//! Punctuation attached to syllables is stripped, and pure-punctuation tokens
//! are discarded.

use alloc::borrow::Cow;
use alloc::string::String;
use alloc::vec::Vec;

use pizza_engine::analysis::Token;
use pizza_engine::analysis::Tokenizer;

use crate::dictionary::DICTIONARY;
use crate::dictionary::MAX_COMPOUND_LEN;

/// A Vietnamese tokenizer that performs dictionary-based compound word detection.
///
/// Single-syllable words pass through unchanged. Multi-syllable compounds are
/// detected via forward maximum matching and emitted as a single token whose
/// term is the space-joined lowercase form.
#[derive(Clone, Debug, Default)]
pub struct VietnameseTokenizer;

impl VietnameseTokenizer {
    pub fn new() -> Self {
        Self
    }
}

/// A syllable span within the input text.
#[derive(Debug, Clone, Copy)]
struct Syllable {
    /// Byte offset of the syllable start (inclusive).
    start: usize,
    /// Byte offset of the syllable end (exclusive).
    end: usize,
}

impl Syllable {
    /// Extract the syllable text from the input, trimming leading/trailing
    /// punctuation while preserving Vietnamese diacritics.
    fn trimmed_text<'a>(&self, text: &'a str) -> &'a str {
        let s = &text[self.start..self.end];
        let s = s.trim_matches(|c: char| c.is_ascii_punctuation() || is_vn_punctuation(c));
        s
    }
}

/// Check if a character is a common Vietnamese / Unicode punctuation mark that
/// shouldn't be part of a word token.
fn is_vn_punctuation(c: char) -> bool {
    matches!(
        c,
        '\u{2013}' | '\u{2014}' |  // en-dash, em-dash
        '\u{2018}' | '\u{2019}' |  // single quotes
        '\u{201C}' | '\u{201D}' |  // double quotes
        '\u{2026}' |               // ellipsis
        '\u{00AB}' | '\u{00BB}' // guillemets
    )
}

/// Split the input into syllable spans (whitespace-delimited).
fn syllable_spans(text: &str) -> Vec<Syllable> {
    let mut spans = Vec::new();
    let mut i = 0;
    let bytes = text.as_bytes();
    let len = bytes.len();

    while i < len {
        // Skip whitespace
        if text[i..].starts_with(|c: char| c.is_whitespace()) {
            let c = text[i..].chars().next().unwrap();
            i += c.len_utf8();
            continue;
        }
        // Collect non-whitespace
        let start = i;
        while i < len {
            if let Some(c) = text[i..].chars().next() {
                if c.is_whitespace() {
                    break;
                }
                i += c.len_utf8();
            } else {
                break;
            }
        }
        if i > start {
            spans.push(Syllable { start, end: i });
        }
    }
    spans
}

impl Tokenizer for VietnameseTokenizer {
    fn tokenize<'a>(&self, text: &'a str) -> Vec<Token<'a>> {
        let spans = syllable_spans(text);
        if spans.is_empty() {
            return Vec::new();
        }

        let mut tokens = Vec::new();
        let mut position: u32 = 0;
        let mut idx = 0;

        while idx < spans.len() {
            let mut best_match_len: usize = 0;

            // Try longest match first (greedy forward maximum matching)
            let max_look = core::cmp::min(MAX_COMPOUND_LEN, spans.len() - idx);
            for window in (2..=max_look).rev() {
                // Build candidate compound from trimmed syllables
                let parts: Vec<&str> = (idx..idx + window)
                    .map(|j| spans[j].trimmed_text(text))
                    .collect();

                // Skip if any part is empty (was pure punctuation)
                if parts.iter().any(|p| p.is_empty()) {
                    continue;
                }

                let candidate: String = parts.join(" ").to_lowercase();
                if DICTIONARY.contains(&candidate) {
                    best_match_len = window;
                    break;
                }
            }

            if best_match_len >= 2 {
                // Emit the compound word as a single token
                let first = &spans[idx];
                let last = &spans[idx + best_match_len - 1];
                let compound_text = &text[first.start..last.end];

                // Build the trimmed + lowercased term
                let parts: Vec<&str> = (idx..idx + best_match_len)
                    .map(|j| spans[j].trimmed_text(text))
                    .collect();
                let term = parts.join(" ");

                tokens.push(Token {
                    term: Cow::Owned(term),
                    start_offset: first.start as u32,
                    end_offset: last.end as u32,
                    position,
                });
                position += 1;
                idx += best_match_len;
            } else {
                // Emit a single syllable
                let span = &spans[idx];
                let trimmed = span.trimmed_text(text);
                if !trimmed.is_empty() {
                    tokens.push(Token {
                        term: Cow::Borrowed(trimmed),
                        start_offset: span.start as u32,
                        end_offset: span.end as u32,
                        position,
                    });
                    position += 1;
                }
                idx += 1;
            }
        }

        tokens
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tokenize(text: &str) -> Vec<String> {
        let t = VietnameseTokenizer::new();
        t.tokenize(text)
            .into_iter()
            .map(|tok| tok.term.to_string())
            .collect()
    }

    #[test]
    fn test_single_syllables() {
        let tokens = tokenize("tôi đi học");
        assert_eq!(tokens, vec!["tôi", "đi", "học"]);
    }

    #[test]
    fn test_compound_word() {
        let tokens = tokenize("sinh viên đại học");
        assert_eq!(tokens, vec!["sinh viên", "đại học"]);
    }

    #[test]
    fn test_mixed_single_and_compound() {
        let tokens = tokenize("các sinh viên đi bệnh viện");
        assert_eq!(tokens, vec!["các", "sinh viên", "đi", "bệnh viện"]);
    }

    #[test]
    fn test_three_syllable_compound() {
        let tokens = tokenize("giá bất động sản tăng");
        assert_eq!(tokens, vec!["giá", "bất động sản", "tăng"]);
    }

    #[test]
    fn test_four_syllable_compound() {
        let tokens = tokenize("phát triển trí tuệ nhân tạo");
        assert_eq!(tokens, vec!["phát triển", "trí tuệ nhân tạo"]);
    }

    #[test]
    fn test_punctuation_stripping() {
        let tokens = tokenize("bệnh viện, bác sĩ.");
        assert_eq!(tokens, vec!["bệnh viện", "bác sĩ"]);
    }

    #[test]
    fn test_empty_input() {
        let tokens = tokenize("");
        assert!(tokens.is_empty());
    }

    #[test]
    fn test_whitespace_only() {
        let tokens = tokenize("   \t\n  ");
        assert!(tokens.is_empty());
    }

    #[test]
    fn test_place_names() {
        let tokens = tokenize("tôi sống ở hà nội");
        assert_eq!(tokens, vec!["tôi", "sống", "ở", "hà nội"]);
    }

    #[test]
    fn test_positions_are_sequential() {
        let t = VietnameseTokenizer::new();
        let tokens = t.tokenize("các sinh viên đi học");
        let positions: Vec<u32> = tokens.iter().map(|t| t.position).collect();
        assert_eq!(positions, vec![0, 1, 2, 3]);
    }

    #[test]
    fn test_offsets_are_correct() {
        let t = VietnameseTokenizer::new();
        let text = "bệnh viện lớn";
        let tokens = t.tokenize(text);
        // "bệnh viện" should span from start to end of "viện"
        assert_eq!(tokens[0].start_offset, 0);
        assert!(tokens[0].end_offset > 0);
        assert_eq!(&tokens[0].term, "bệnh viện");
    }
}
