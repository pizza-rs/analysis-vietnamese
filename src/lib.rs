//! # pizza-analysis-vietnamese
//!
//! Vietnamese text analysis plugin for INFINI Pizza.
//!
//! Provides compound-word-aware tokenization via forward maximum matching
//! against an embedded Vietnamese word dictionary, plus Vietnamese-specific
//! normalization and stop word removal.
//!
//! ## Registered components
//!
//! | Name | Type | Description |
//! |------|------|-------------|
//! | `vietnamese_tokenizer` | Tokenizer | Dictionary-based compound word tokenizer |
//! | `vietnamese_normalization` | TokenFilter | Đ/đ → d normalization |
//! | `vietnamese_stop` | TokenFilter | Extended Vietnamese stop words (200+) |
//! | `vietnamese` | Analyzer | Full pipeline: normalize → tokenize → lowercase → stop |
//!
//! ## Compound Word Tokenization
//!
//! Vietnamese is written with spaces between syllables, but words can span
//! multiple syllables (e.g., `sinh viên` = "student", `bệnh viện` = "hospital").
//! The tokenizer uses forward maximum matching to detect compound words from
//! a built-in dictionary of ~2,500 common multi-syllable entries.

#![cfg_attr(not(feature = "std"), no_std)]

extern crate alloc;

mod dictionary;
mod normalize;
pub mod register;
mod stop;
mod tokenizer;

pub use normalize::VietnameseNormalizationFilter;
pub use register::register_all;
pub use stop::VietnameseStopFilter;
pub use tokenizer::VietnameseTokenizer;
