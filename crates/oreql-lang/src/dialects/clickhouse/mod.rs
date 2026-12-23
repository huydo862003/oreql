use std::sync::LazyLock;

use crate::base_dialect::{DialectParser, DialectParserConfig, DialectTokenizerConfig};

/// Clickhouse dialect
pub struct ClickhouseDialect;

impl DialectParser for ClickhouseDialect {
  fn tokenizer_config() -> &'static DialectTokenizerConfig<Self> {
    static CONFIG: LazyLock<DialectTokenizerConfig<ClickhouseDialect>> =
      LazyLock::new(DialectTokenizerConfig::default);
    &CONFIG
  }
  fn parser_config() -> &'static DialectParserConfig<Self> {
    static CONFIG: LazyLock<DialectParserConfig<ClickhouseDialect>> =
      LazyLock::new(DialectParserConfig::default);
    &CONFIG
  }
}

#[cfg(test)]
mod tests;
