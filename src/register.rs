//! Registration of Vietnamese analysis components into the global factory.

use alloc::boxed::Box;
use alloc::vec;
use pizza_engine::analysis::AnalysisFactory;
use pizza_engine::analysis::Analyzer;
use pizza_engine::analysis::TokenFilter;

use crate::normalize::VietnameseNormalizationFilter;
use crate::stop::VietnameseStopFilter;
use crate::tokenizer::VietnameseTokenizer;

/// Registers all Vietnamese analysis components with the given factory.
///
/// ## Registered components
///
/// | Name | Type | Description |
/// |------|------|-------------|
/// | `vietnamese_tokenizer` | Tokenizer | Dictionary-based compound word tokenizer |
/// | `vietnamese_normalization` | TokenFilter | Đ/đ → d + lowercase |
/// | `vietnamese_stop` | TokenFilter | Extended Vietnamese stop words (200+) |
/// | `vietnamese` | Analyzer | VietnameseTokenizer → normalize → stop |
pub fn register_all(factory: &mut AnalysisFactory) {
    // Register individual components for custom pipeline building
    factory.register_tokenizer("vietnamese_tokenizer", Box::new(VietnameseTokenizer::new()));
    factory.register_token_filter(
        "vietnamese_normalization",
        Box::new(VietnameseNormalizationFilter::new()),
    );
    factory.register_token_filter("vietnamese_stop", Box::new(VietnameseStopFilter::new()));

    // Register the composite analyzer:
    // VietnameseTokenizer → VietnameseNormalizationFilter → VietnameseStopFilter
    let filters: Vec<Box<dyn TokenFilter>> = vec![
        Box::new(VietnameseNormalizationFilter::new()),
        Box::new(VietnameseStopFilter::new()),
    ];

    factory.register_analyzer(
        "vietnamese",
        Analyzer::new(vec![], Box::new(VietnameseTokenizer::new()), filters),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_register_all_no_panic() {
        let mut factory = AnalysisFactory::new();
        register_all(&mut factory);
    }

    #[test]
    fn test_tokenizer_registered() {
        let mut factory = AnalysisFactory::new();
        register_all(&mut factory);
        assert!(factory.get_tokenizer("vietnamese_tokenizer").is_some());
    }

    #[test]
    fn test_filters_registered() {
        let mut factory = AnalysisFactory::new();
        register_all(&mut factory);
        assert!(factory
            .get_token_filter("vietnamese_normalization")
            .is_some());
        assert!(factory.get_token_filter("vietnamese_stop").is_some());
    }

    #[test]
    fn test_analyzer_registered() {
        let mut factory = AnalysisFactory::new();
        register_all(&mut factory);
        assert!(factory.get_analyzer("vietnamese").is_some());
    }

    #[test]
    fn test_analyzer_end_to_end() {
        let mut factory = AnalysisFactory::new();
        register_all(&mut factory);
        let analyzer = factory.get_analyzer("vietnamese").unwrap();

        let mut input = String::from("Các sinh viên Đại học đi bệnh viện");
        let tokens = analyzer.analyze_and_return_tokens(&mut input);
        let terms: Vec<&str> = tokens.iter().map(|t| t.term.as_ref()).collect();

        // "các" is a stop word → removed
        // "sinh viên" → compound
        // "đại học" → compound, Đ→d by normalizer
        // "đi" → stop word → removed
        // "bệnh viện" → compound
        assert!(terms.contains(&"sinh viên"));
        assert!(terms.contains(&"bệnh viện"));
        // "các" and "đi" should be removed as stop words
        assert!(!terms.contains(&"các"));
        assert!(!terms.contains(&"đi"));
    }
}
