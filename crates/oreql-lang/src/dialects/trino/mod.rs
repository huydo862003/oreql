use std::sync::LazyLock;

use crate::base_dialect::{DialectParser, DialectParserConfig, DialectTokenizerConfig};

/// Trino dialect
pub struct TrinoDialect;

impl DialectParser for TrinoDialect {
  fn tokenizer_config() -> &'static DialectTokenizerConfig<Self> {
    static CONFIG: LazyLock<DialectTokenizerConfig<TrinoDialect>> =
      LazyLock::new(DialectTokenizerConfig::default);
    &CONFIG
  }
  fn parser_config() -> &'static DialectParserConfig<Self> {
    static CONFIG: LazyLock<DialectParserConfig<TrinoDialect>> =
      LazyLock::new(DialectParserConfig::default);
    &CONFIG
  }
}

#[cfg(test)]
mod tests;
