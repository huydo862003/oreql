use crate::base_dialect::{DialectParser, DialectParserConfig, DialectTokenizerConfig};

mod handlers;
mod parser_config;
mod tokenizer_config;

#[cfg(test)]
mod tests;

use parser_config::DATABRICKS_PARSER_CONFIG;
use tokenizer_config::DATABRICKS_TOKENIZER_CONFIG;

/// Databricks dialect
pub struct DatabricksDialect;

impl DialectParser for DatabricksDialect {
  fn tokenizer_config() -> &'static DialectTokenizerConfig<Self> {
    &DATABRICKS_TOKENIZER_CONFIG
  }
  fn parser_config() -> &'static DialectParserConfig<Self> {
    &DATABRICKS_PARSER_CONFIG
  }
}
