use crate::base_dialect::{DialectParser, DialectParserConfig, DialectTokenizerConfig};

mod handlers;
mod parser_config;
mod tokenizer_config;

#[cfg(test)]
mod tests;

use parser_config::TRINO_PARSER_CONFIG;
use tokenizer_config::TRINO_TOKENIZER_CONFIG;

/// Trino dialect
pub struct TrinoDialect;

impl DialectParser for TrinoDialect {
  fn tokenizer_config() -> &'static DialectTokenizerConfig<Self> {
    &TRINO_TOKENIZER_CONFIG
  }
  fn parser_config() -> &'static DialectParserConfig<Self> {
    &TRINO_PARSER_CONFIG
  }
}
