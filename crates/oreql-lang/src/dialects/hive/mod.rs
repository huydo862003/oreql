use std::sync::LazyLock;

use crate::base_dialect::{DialectParser, DialectParserConfig, DialectTokenizerConfig};

/// Hive dialect
pub struct HiveDialect;

impl DialectParser for HiveDialect {
  fn tokenizer_config() -> &'static DialectTokenizerConfig<Self> {
    static CONFIG: LazyLock<DialectTokenizerConfig<HiveDialect>> =
      LazyLock::new(DialectTokenizerConfig::default);
    &CONFIG
  }
  fn parser_config() -> &'static DialectParserConfig<Self> {
    static CONFIG: LazyLock<DialectParserConfig<HiveDialect>> =
      LazyLock::new(DialectParserConfig::default);
    &CONFIG
  }
}
