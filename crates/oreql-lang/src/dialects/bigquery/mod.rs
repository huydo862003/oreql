use std::sync::LazyLock;

use crate::base_dialect::{DialectParser, DialectParserConfig, DialectTokenizerConfig};

/// Bigquery dialect
pub struct BigqueryDialect;

impl DialectParser for BigqueryDialect {
  fn tokenizer_config() -> &'static DialectTokenizerConfig<Self> {
    static CONFIG: LazyLock<DialectTokenizerConfig<BigqueryDialect>> =
      LazyLock::new(DialectTokenizerConfig::default);
    &CONFIG
  }
  fn parser_config() -> &'static DialectParserConfig<Self> {
    static CONFIG: LazyLock<DialectParserConfig<BigqueryDialect>> =
      LazyLock::new(DialectParserConfig::default);
    &CONFIG
  }
}

#[cfg(test)]
mod tests;
