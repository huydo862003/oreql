use crate::base_dialect::{
  DialectParser, DialectParserConfig, DialectTokenizerConfig, ParserContext,
  TokenizeOperatorConfig, TokenizePrefixedStringConfig,
};
use crate::{OreqlString, OreqlSyntaxKind};

mod handlers;
mod parser_config;
mod tokenizer_config;

#[cfg(test)]
mod tests;

/// Oracle dialect
pub struct OracleDialect;

impl DialectParser for OracleDialect {
  fn tokenizer_config() -> &'static DialectTokenizerConfig<Self> {
    &tokenizer_config::ORACLE_TOKENIZER_CONFIG
  }

  fn parser_config() -> &'static DialectParserConfig<Self> {
    &parser_config::ORACLE_PARSER_CONFIG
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
    if matches!(bytes.get(offset), Some(b'q' | b'Q'))
      && bytes.get(offset + 1) == Some(&b'\'')
      && let Some(&open_delimiter) = bytes.get(offset + 2)
    {
      let close_delimiter = match open_delimiter {
        b'[' => b']',
        b'(' => b')',
        b'{' => b'}',
        b'<' => b'>',
        other => other,
      };
      let mut cursor = offset + 3;
      while cursor + 1 < bytes.len() {
        if bytes[cursor] == close_delimiter && bytes[cursor + 1] == b'\'' {
          return Some(context.emit_token(
            OreqlSyntaxKind::String,
            (cursor + 2) - offset,
          ));
        }
        cursor += 1;
      }
    }
    context.tokenize_prefixed_string(config)
  }

  // Oracle bind parameters (`:name`, `:1`) are handled here
  fn tokenize_operator(
    context: &mut ParserContext<'_>,
    config: &TokenizeOperatorConfig<'_>,
  ) -> Option<(OreqlSyntaxKind, OreqlString)> {
    let bytes = context.source_bytes();
    let offset = context.byte_offset();
    if bytes.get(offset..offset + 3) == Some(b"(+)") {
      return Some(context.emit_token(OreqlSyntaxKind::OuterJoinPlus, 3));
    }
    if bytes.get(offset) == Some(&b':')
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
      return Some(context.emit_token(OreqlSyntaxKind::Parameter, len));
    }

    // Base operators
    context.tokenize_operator(config)
  }

  fn tokenize_number_lit(context: &mut ParserContext<'_>) -> (OreqlSyntaxKind, OreqlString) {
    let bytes = context.source_bytes();
    let offset = context.byte_offset();
    if bytes.get(offset).is_some_and(u8::is_ascii_digit) {
      let mut len = 1;
      while let Some(&byte) = bytes.get(offset + len) {
        if byte.is_ascii_digit() || byte == b'.' || byte == b'_' {
          len += 1;
        } else {
          break;
        }
      }
      if matches!(
        bytes.get(offset + len),
        Some(b'f' | b'F' | b'd' | b'D')
      ) && !bytes
        .get(offset + len + 1)
        .is_some_and(|next_byte| next_byte.is_ascii_alphanumeric() || *next_byte == b'_')
      {
        return context.emit_token(OreqlSyntaxKind::Number, len + 1);
      }
    }
    context.tokenize_number_lit()
  }

  fn parse_insert(context: &mut ParserContext<'_>) {
    handlers::parse_oracle_insert(context);
  }
}
