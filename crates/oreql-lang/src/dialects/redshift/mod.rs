use crate::base_dialect::{DialectParser, DialectParserConfig, DialectTokenizerConfig};

mod handlers;
mod parser_config;
mod tokenizer_config;

#[cfg(test)]
mod tests;

pub struct RedshiftDialect;

impl DialectParser for RedshiftDialect {
  fn tokenizer_config() -> &'static DialectTokenizerConfig<Self> {
    &tokenizer_config::REDSHIFT_TOKENIZER_CONFIG
  }

  fn parser_config() -> &'static DialectParserConfig<Self> {
    &parser_config::REDSHIFT_PARSER_CONFIG
  }
}
