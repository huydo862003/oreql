mod handlers;
mod parser_config;
mod tokenizer_config;

#[cfg(test)]
mod tests;

use crate::base_dialect::{DialectParser, DialectParserConfig, DialectTokenizerConfig};
use crate::dialects::sqlite::{
  parser_config::SQLITE_PARSER_CONFIG, tokenizer_config::SQLITE_TOKENIZER_CONFIG,
};

/// Sqlite dialect
pub struct SqliteDialect;

impl DialectParser for SqliteDialect {
  fn tokenizer_config() -> &'static DialectTokenizerConfig<Self> {
    &SQLITE_TOKENIZER_CONFIG
  }
  fn parser_config() -> &'static DialectParserConfig<Self> {
    &SQLITE_PARSER_CONFIG
  }
}
