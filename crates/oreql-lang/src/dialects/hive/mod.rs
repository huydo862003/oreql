use crate::base_dialect::{DialectParser, DialectParserConfig, DialectTokenizerConfig};

pub(crate) mod handlers;
mod parser_config;
mod tokenizer_config;

#[cfg(test)]
mod tests;

/// Hive dialect
pub struct HiveDialect;

impl DialectParser for HiveDialect {
  fn tokenizer_config() -> &'static DialectTokenizerConfig<Self> {
    &tokenizer_config::HIVE_TOKENIZER_CONFIG
  }
  fn parser_config() -> &'static DialectParserConfig<Self> {
    &parser_config::HIVE_PARSER_CONFIG
  }
}
