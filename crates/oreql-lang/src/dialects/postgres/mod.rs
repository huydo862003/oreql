use std::sync::LazyLock;

use crate::base_dialect::{DialectParser, DialectParserConfig, DialectTokenizerConfig};

/// Postgres dialect
pub struct PostgresDialect;

impl DialectParser for PostgresDialect {
  fn tokenizer_config() -> &'static DialectTokenizerConfig<Self> {
    static CONFIG: LazyLock<DialectTokenizerConfig<PostgresDialect>> =
      LazyLock::new(DialectTokenizerConfig::default);
    &CONFIG
  }
  fn parser_config() -> &'static DialectParserConfig<Self> {
    static CONFIG: LazyLock<DialectParserConfig<PostgresDialect>> =
      LazyLock::new(DialectParserConfig::default);
    &CONFIG
  }
}
