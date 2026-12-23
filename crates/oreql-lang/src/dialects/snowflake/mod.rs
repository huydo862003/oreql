use std::sync::LazyLock;

use crate::base_dialect::{DialectParser, DialectParserConfig, DialectTokenizerConfig};

/// Snowflake dialect
pub struct SnowflakeDialect;

impl DialectParser for SnowflakeDialect {
  fn tokenizer_config() -> &'static DialectTokenizerConfig<Self> {
    static CONFIG: LazyLock<DialectTokenizerConfig<SnowflakeDialect>> =
      LazyLock::new(DialectTokenizerConfig::default);
    &CONFIG
  }
  fn parser_config() -> &'static DialectParserConfig<Self> {
    static CONFIG: LazyLock<DialectParserConfig<SnowflakeDialect>> =
      LazyLock::new(DialectParserConfig::default);
    &CONFIG
  }
}

#[cfg(test)]
mod tests;
