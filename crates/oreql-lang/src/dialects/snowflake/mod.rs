use crate::base_dialect::{
  DialectParser, DialectParserConfig, DialectTokenizerConfig, ParserContext,
  TokenizeHeredocStringConfig, TokenizeIdentifierConfig, TokenizeOperatorConfig,
};
use crate::{OreqlString, OreqlSyntaxKind};

mod handlers;
mod parser_config;
mod tokenizer_config;

#[cfg(test)]
mod tests;

use parser_config::SNOWFLAKE_PARSER_CONFIG;
use tokenizer_config::SNOWFLAKE_TOKENIZER_CONFIG;

/// Snowflake dialect
pub struct SnowflakeDialect;

impl DialectParser for SnowflakeDialect {
  fn tokenizer_config() -> &'static DialectTokenizerConfig<Self> {
    &SNOWFLAKE_TOKENIZER_CONFIG
  }
  fn parser_config() -> &'static DialectParserConfig<Self> {
    &SNOWFLAKE_PARSER_CONFIG
  }

  // Extend identifier scanning to include `$` within names (e.g. SYSTEM$TYPEOF)
  fn tokenize_identifier_or_keyword(
    context: &mut ParserContext<'_>,
    config: &TokenizeIdentifierConfig<'_>,
  ) -> (OreqlSyntaxKind, OreqlString) {
    let start = context.byte_offset() as u32;
    let (kind, string) = context.tokenize_identifier_or_keyword(config);
    // If the next byte is `$` followed by an alphanumeric/underscore, extend the identifier
    // This handles Snowflake system function names like SYSTEM$TYPEOF
    let offset = context.byte_offset();
    if context.source_bytes().get(offset) == Some(&b'$')
      && let Some(&next) = context.source_bytes().get(offset + 1)
      && (next.is_ascii_alphanumeric() || next == b'_')
    {
      context.advance_byte(); // `$`
      while context
        .peek_byte()
        .is_some_and(|b| b.is_ascii_alphanumeric() || b == b'_')
      {
        context.advance_byte();
      }
      return (
        OreqlSyntaxKind::Identifier,
        OreqlString {
          start_byte_offset: start,
          end_byte_offset: context.byte_offset() as u32,
        },
      );
    }
    (kind, string)
  }

  // Skip heredoc check for `$name` session variables: handled in tokenize_operator
  fn tokenize_heredoc_string(
    context: &mut ParserContext<'_>,
    config: &TokenizeHeredocStringConfig<'_>,
  ) -> Option<(OreqlSyntaxKind, OreqlString)> {
    let bytes = context.source_bytes();
    let offset = context.byte_offset();
    if bytes.get(offset) == Some(&b'$')
      && let Some(&next) = bytes.get(offset + 1)
      && (next.is_ascii_alphanumeric() || next == b'_')
    {
      return None;
    }
    context.tokenize_heredoc_string(config)
  }

  // Snowflake session variables (`$var_name`) tokenized as SessionParameter
  fn tokenize_operator(
    context: &mut ParserContext<'_>,
    config: &TokenizeOperatorConfig<'_>,
  ) -> Option<(OreqlSyntaxKind, OreqlString)> {
    let bytes = context.source_bytes();
    let offset = context.byte_offset();
    if bytes.get(offset) == Some(&b'$')
      && let Some(&next) = bytes.get(offset + 1)
      && (next.is_ascii_alphanumeric() || next == b'_')
    {
      let mut len = 2;
      while let Some(&byte) = bytes.get(offset + len) {
        if byte.is_ascii_alphanumeric() || byte == b'_' {
          len += 1;
        } else {
          break;
        }
      }
      return Some(context.emit_token(OreqlSyntaxKind::SessionParameter, len));
    }
    context.tokenize_operator(config)
  }
}
