use std::sync::LazyLock;

use crate::base_dialect::{DialectParser, DialectParserConfig, DialectTokenizerConfig};

/// Spark dialect
pub struct SparkDialect;

impl DialectParser for SparkDialect {
  fn tokenizer_config() -> &'static DialectTokenizerConfig<Self> {
    static CONFIG: LazyLock<DialectTokenizerConfig<SparkDialect>> =
      LazyLock::new(DialectTokenizerConfig::default);
    &CONFIG
  }
  fn parser_config() -> &'static DialectParserConfig<Self> {
    static CONFIG: LazyLock<DialectParserConfig<SparkDialect>> =
      LazyLock::new(DialectParserConfig::default);
    &CONFIG
  }
}

#[cfg(test)]
mod tests;
