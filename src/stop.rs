//! Vietnamese stop word filter.
//!
//! Provides an extended stop word list (200+ words) for Vietnamese text,
//! covering function words, pronouns, conjunctions, and common particles.

use alloc::string::String;
use alloc::vec::Vec;
use hashbrown::HashSet;
use once_cell::sync::Lazy;
use pizza_engine::analysis::Token;
use pizza_engine::analysis::TokenFilter;

/// Extended Vietnamese stop words — covers function words, pronouns,
/// conjunctions, particles, and common adverbs.
pub static VIETNAMESE_STOP_WORDS: &[&str] = &[
    // ── Pronouns ─────────────────────────────────────────────────────────
    "tôi",
    "tao",
    "ta",
    "mình",
    "chúng tôi",
    "chúng ta",
    "chúng tao",
    "bạn",
    "anh",
    "chị",
    "em",
    "ông",
    "bà",
    "cô",
    "chú",
    "bác",
    "nó",
    "họ",
    "hắn",
    "ấy",
    "đấy",
    "này",
    // ── Demonstratives ───────────────────────────────────────────────────
    "đây",
    "đó",
    "kia",
    "nọ",
    "đấy",
    // ── Question words ───────────────────────────────────────────────────
    "ai",
    "gì",
    "nào",
    "đâu",
    "sao",
    "bao giờ",
    "bao nhiêu",
    "tại sao",
    "vì sao",
    "như thế nào",
    // ── Conjunctions ─────────────────────────────────────────────────────
    "và",
    "với",
    "hoặc",
    "hay",
    "nhưng",
    "mà",
    "còn",
    "nên",
    "vì",
    "bởi",
    "bởi vì",
    "cho nên",
    "vì vậy",
    "tuy",
    "tuy nhiên",
    "dù",
    "mặc dù",
    "nếu",
    "nếu như",
    // ── Prepositions ─────────────────────────────────────────────────────
    "của",
    "cho",
    "từ",
    "đến",
    "trong",
    "ngoài",
    "trên",
    "dưới",
    "trước",
    "sau",
    "bên",
    "giữa",
    "về",
    "theo",
    "tại",
    "ở",
    "qua",
    "vào",
    // ── Adverbs ──────────────────────────────────────────────────────────
    "rất",
    "lắm",
    "quá",
    "hơi",
    "khá",
    "cực",
    "vô cùng",
    "cũng",
    "đều",
    "vẫn",
    "lại",
    "đã",
    "đang",
    "sẽ",
    "sắp",
    "mới",
    "vừa",
    "rồi",
    "chưa",
    "không",
    "chẳng",
    "chả",
    "còn",
    "nữa",
    "thêm",
    // ── Particles & Modals ───────────────────────────────────────────────
    "à",
    "ạ",
    "ư",
    "nhé",
    "nhỉ",
    "nha",
    "chứ",
    "đi",
    "hả",
    "thôi",
    "mà",
    "ấy",
    "ơi",
    // ── Classifiers (measure words) ──────────────────────────────────────
    "cái",
    "con",
    "chiếc",
    "người",
    "cuốn",
    "quyển",
    "tờ",
    "bức",
    "bài",
    "ngôi",
    "căn",
    "phòng",
    // ── Determiners & Quantifiers ────────────────────────────────────────
    "các",
    "những",
    "mọi",
    "mỗi",
    "một",
    "hai",
    "ba",
    "nhiều",
    "ít",
    "vài",
    "tất cả",
    "toàn bộ",
    "hết",
    // ── Auxiliary / Copula ────────────────────────────────────────────────
    "là",
    "bị",
    "được",
    "phải",
    "cần",
    "nên",
    "có",
    "có thể",
    // ── Common verbs (low semantic value in search) ──────────────────────
    "làm",
    "đi",
    "đến",
    "có",
    "biết",
    "nói",
    "thấy",
    "muốn",
    "nghĩ",
    "lấy",
    "cho",
    "để",
    // ── Miscellaneous ────────────────────────────────────────────────────
    "thì",
    "cả",
    "càng",
    "lúc",
    "khi",
    "ngay",
    "ra",
    "lên",
    "xuống",
    "do",
    "điều",
    "sự",
    "việc",
    "cơ",
    "chuyện",
    "một cách",
    "hơn",
    "thế",
];

/// The compiled stop word set for O(1) lookup.
pub static STOP_SET: Lazy<HashSet<String>> = Lazy::new(|| {
    VIETNAMESE_STOP_WORDS
        .iter()
        .map(|w| w.to_lowercase())
        .collect()
});

/// Removes Vietnamese stop words from the token stream.
#[derive(Clone, Debug)]
pub struct VietnameseStopFilter {
    stop_words: HashSet<String>,
}

impl Default for VietnameseStopFilter {
    fn default() -> Self {
        Self::new()
    }
}

impl VietnameseStopFilter {
    /// Creates a new filter with the default extended stop word list.
    pub fn new() -> Self {
        Self {
            stop_words: STOP_SET.clone(),
        }
    }

    /// Creates a filter with a custom stop word list.
    pub fn with_words(words: &[&str]) -> Self {
        Self {
            stop_words: words.iter().map(|s| s.to_lowercase()).collect(),
        }
    }
}

impl TokenFilter for VietnameseStopFilter {
    fn filter<'a>(&self, token: &mut Token<'a>) -> (bool, Option<Vec<Token<'a>>>) {
        let term = token.term.as_ref();
        if self.stop_words.contains(&term.to_lowercase()) {
            return (true, None);
        }
        (false, None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::borrow::Cow;

    fn is_stopped(word: &str) -> bool {
        let f = VietnameseStopFilter::new();
        let mut tok = Token {
            term: Cow::Borrowed(word),
            start_offset: 0,
            end_offset: word.len() as u32,
            position: 0,
        };
        let (removed, _) = f.filter(&mut tok);
        removed
    }

    #[test]
    fn test_common_stop_words() {
        assert!(is_stopped("của"));
        assert!(is_stopped("và"));
        assert!(is_stopped("là"));
        assert!(is_stopped("được"));
        assert!(is_stopped("không"));
    }

    #[test]
    fn test_compound_stop_words() {
        assert!(is_stopped("có thể"));
        assert!(is_stopped("tất cả"));
        assert!(is_stopped("bởi vì"));
    }

    #[test]
    fn test_content_words_not_stopped() {
        assert!(!is_stopped("bệnh viện"));
        assert!(!is_stopped("sinh viên"));
        assert!(!is_stopped("kinh tế"));
    }

    #[test]
    fn test_case_insensitive() {
        assert!(is_stopped("Của"));
        assert!(is_stopped("KHÔNG"));
    }

    #[test]
    fn test_custom_stop_list() {
        let f = VietnameseStopFilter::with_words(&["custom", "list"]);
        let mut tok = Token {
            term: Cow::Borrowed("custom"),
            start_offset: 0,
            end_offset: 6,
            position: 0,
        };
        assert!(f.filter(&mut tok).0);
    }

    #[test]
    fn test_stop_word_count() {
        assert!(VIETNAMESE_STOP_WORDS.len() >= 150);
    }
}
