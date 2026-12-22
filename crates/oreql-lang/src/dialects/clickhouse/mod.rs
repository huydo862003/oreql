use crate::base_dialect::{DialectParser, DialectParserConfig, DialectTokenizerConfig};

mod handlers;
mod parser_config;
mod tokenizer_config;

#[cfg(test)]
mod tests;

use parser_config::CLICKHOUSE_PARSER_CONFIG;
use tokenizer_config::CLICKHOUSE_TOKENIZER_CONFIG;

/// Clickhouse dialect
pub struct ClickhouseDialect;

impl DialectParser for ClickhouseDialect {
  fn tokenizer_config() -> &'static DialectTokenizerConfig<Self> {
    &CLICKHOUSE_TOKENIZER_CONFIG
  }
  fn parser_config() -> &'static DialectParserConfig<Self> {
    &CLICKHOUSE_PARSER_CONFIG
  }
}
