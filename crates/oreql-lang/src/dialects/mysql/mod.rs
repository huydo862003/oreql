use crate::base_dialect::{
  DialectParser, DialectParserConfig, DialectTokenizerConfig, ParserContext,
};

mod handlers;
mod parser_config;
mod tokenizer_config;

#[cfg(test)]
mod tests;

/// MySQL dialect
pub struct MysqlDialect;

impl DialectParser for MysqlDialect {
  fn tokenizer_config() -> &'static DialectTokenizerConfig<Self> {
    &tokenizer_config::MYSQL_TOKENIZER_CONFIG
  }
  fn parser_config() -> &'static DialectParserConfig<Self> {
    &parser_config::MYSQL_PARSER_CONFIG
  }
  fn parse_load_statement(context: &mut ParserContext<'_>) {
    handlers::parse_load_statement(context);
  }
}
