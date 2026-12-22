use crate::base_dialect::{DialectParser, DialectParserConfig, DialectTokenizerConfig};

mod handlers;
mod parser_config;
mod tokenizer_config;

#[cfg(test)]
mod tests;

use parser_config::SPARK_PARSER_CONFIG;
use tokenizer_config::SPARK_TOKENIZER_CONFIG;

/// Spark dialect
pub struct SparkDialect;

impl DialectParser for SparkDialect {
  fn tokenizer_config() -> &'static DialectTokenizerConfig<Self> {
    &SPARK_TOKENIZER_CONFIG
  }
  fn parser_config() -> &'static DialectParserConfig<Self> {
    &SPARK_PARSER_CONFIG
  }
}
