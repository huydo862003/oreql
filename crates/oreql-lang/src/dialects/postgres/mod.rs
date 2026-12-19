use crate::base_dialect::{
  DialectParser, DialectParserConfig, DialectTokenizerConfig, ParserContext,
  TokenizeHeredocStringConfig,
};
use crate::{OreqlString, OreqlSyntaxKind};

mod handlers;
mod parser_config;
mod tokenizer_config;

#[cfg(test)]
mod tests;

/// Postgres dialect
pub struct PostgresDialect;

impl DialectParser for PostgresDialect {
  fn tokenizer_config() -> &'static DialectTokenizerConfig<Self> {
    &tokenizer_config::POSTGRES_TOKENIZER_CONFIG
  }
  fn parser_config() -> &'static DialectParserConfig<Self> {
    &parser_config::POSTGRES_PARSER_CONFIG
  }

  fn parse_create_index_post_column(context: &mut ParserContext<'_>) {
    handlers::parse_create_index_column_opclass(context);
  }

  fn tokenize_heredoc_string(
    context: &mut ParserContext<'_>,
    config: &TokenizeHeredocStringConfig<'_>,
  ) -> Option<(OreqlSyntaxKind, OreqlString)> {
    let open_len = config.open.len();
    let after_open = &context.source_bytes()[context.byte_offset() + open_len..];
    if let Some(&first) = after_open.first()
      && first.is_ascii_digit()
    {
      let digit_count = after_open
        .iter()
        .take_while(|byte| byte.is_ascii_digit())
        .count();
      if after_open.get(digit_count) != Some(&config.close.as_bytes()[0]) {
        return Some(context.emit_token(
          OreqlSyntaxKind::Parameter,
          open_len + digit_count,
        ));
      }
    }
    context.tokenize_heredoc_string(config)
  }
}
