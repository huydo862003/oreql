use crate::base_dialect::{
  DialectParser, DialectParserConfig, DialectTokenizerConfig, ParserContext,
  TokenizeHeredocStringConfig,
};
use crate::{OreqlString, OreqlSyntaxKind};

mod handlers;
mod parser_config;
mod tokenizer_config;

/// DuckDB dialect
pub struct DuckdbDialect;

impl DialectParser for DuckdbDialect {
  fn tokenizer_config() -> &'static DialectTokenizerConfig<Self> {
    &tokenizer_config::DUCKDB_TOKENIZER_CONFIG
  }

  fn parser_config() -> &'static DialectParserConfig<Self> {
    &parser_config::DUCKDB_PARSER_CONFIG
  }

  /// Intercept `$digits` and `$identifier` as `Variable` instead of heredoc strings
  fn tokenize_heredoc_string(
    context: &mut ParserContext<'_>,
    config: &TokenizeHeredocStringConfig<'_>,
  ) -> Option<(OreqlSyntaxKind, OreqlString)> {
    let open_len = config.open.len();
    let after_open = &context.source_bytes()[context.byte_offset() + open_len..];
    // $digits or $identifier -> Variable token (parameter/named placeholder)
    let var_len = after_open
      .iter()
      .take_while(|&&b| b.is_ascii_alphanumeric() || b == b'_')
      .count();
    if var_len > 0 {
      return Some(context.emit_token(
        OreqlSyntaxKind::Variable,
        open_len + var_len,
      ));
    }
    context.tokenize_heredoc_string(config)
  }
}

#[cfg(test)]
mod tests;
