use std::sync::LazyLock;

use crate::base_dialect::{DialectParser, DialectParserConfig, DialectTokenizerConfig};

/// Duckdb dialect
pub struct DuckdbDialect;

impl DialectParser for DuckdbDialect {
  fn tokenizer_config() -> &'static DialectTokenizerConfig<Self> {
    static CONFIG: LazyLock<DialectTokenizerConfig<DuckdbDialect>> =
      LazyLock::new(DialectTokenizerConfig::default);
    &CONFIG
  }
  fn parser_config() -> &'static DialectParserConfig<Self> {
    static CONFIG: LazyLock<DialectParserConfig<DuckdbDialect>> =
      LazyLock::new(DialectParserConfig::default);
    &CONFIG
  }
}
