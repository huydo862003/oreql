use crate::base_dialect::{
  DialectParser, DialectParserConfig, DialectTokenizerConfig, ParserContext,
  TokenizeOperatorConfig, TokenizePrefixedStringConfig, TokenizeVariableConfig,
};
use crate::{OreqlString, OreqlSyntaxKind};

mod handlers;
mod parser_config;
mod tokenizer_config;

#[cfg(test)]
mod tests;

/// Tsql dialect
pub struct TsqlDialect;

impl DialectParser for TsqlDialect {
  fn tokenizer_config() -> &'static DialectTokenizerConfig<Self> {
    &tokenizer_config::TSQL_TOKENIZER_CONFIG
  }

  fn parser_config() -> &'static DialectParserConfig<Self> {
    &parser_config::TSQL_PARSER_CONFIG
  }

  fn tokenize_prefixed_string(
    context: &mut ParserContext<'_>,
    config: &TokenizePrefixedStringConfig<'_>,
  ) -> Option<(OreqlSyntaxKind, OreqlString)> {
    let bytes = context.source_bytes();
    let offset = context.byte_offset();
    if matches!(bytes.get(offset), Some(b'n' | b'N')) && bytes.get(offset + 1) == Some(&b'\'') {
      let mut cursor = offset + 2;
      while cursor < bytes.len() {
        if bytes[cursor] == b'\'' {
          if bytes.get(cursor + 1) == Some(&b'\'') {
            cursor += 2;
            continue;
          }
          return Some(context.emit_token(
            OreqlSyntaxKind::String,
            (cursor + 1) - offset,
          ));
        }
        cursor += 1;
      }
    }
    context.tokenize_prefixed_string(config)
  }

  fn tokenize_operator(
    context: &mut ParserContext<'_>,
    config: &TokenizeOperatorConfig<'_>,
  ) -> Option<(OreqlSyntaxKind, OreqlString)> {
    let bytes = context.source_bytes();
    let offset = context.byte_offset();
    if matches!(bytes.get(offset), Some(b'@' | b'#')) {
      let first = bytes[offset];
      let mut len = if bytes.get(offset + 1) == Some(&first) {
        2
      } else {
        1
      };
      if let Some(&next) = bytes.get(offset + len)
        && (next.is_ascii_alphabetic() || next == b'_')
      {
        len += 1;
        while let Some(&byte) = bytes.get(offset + len) {
          if byte.is_ascii_alphanumeric() || byte == b'_' {
            len += 1;
          } else {
            break;
          }
        }
        let kind = if first == b'@' {
          OreqlSyntaxKind::Parameter
        } else {
          OreqlSyntaxKind::Identifier
        };
        return Some(context.emit_token(kind, len));
      }
    }
    context.tokenize_operator(config)
  }

  fn tokenize_variable(
    context: &mut ParserContext<'_>,
    config: &TokenizeVariableConfig<'_>,
  ) -> (OreqlSyntaxKind, OreqlString) {
    let bytes = context.source_bytes();
    let offset = context.byte_offset();
    if matches!(bytes.get(offset), Some(b'@' | b'#')) {
      let first = bytes[offset];
      let mut len = 1;
      if bytes.get(offset + 1) == Some(&first) {
        len = 2;
      }
      if let Some(&next) = bytes.get(offset + len)
        && (next.is_ascii_alphabetic() || next == b'_')
      {
        len += 1;
        while let Some(&byte) = bytes.get(offset + len) {
          if byte.is_ascii_alphanumeric() || byte == b'_' {
            len += 1;
          } else {
            break;
          }
        }
        let kind = if first == b'@' {
          OreqlSyntaxKind::Parameter
        } else {
          OreqlSyntaxKind::Identifier
        };
        return context.emit_token(kind, len);
      }
    }
    context.tokenize_variable(config)
  }

  fn parse_alter_column_action(context: &mut ParserContext<'_>) {
    handlers::parse_alter_column_action(context);
  }
}
