use crate::dialects::parse::DialectParser;
use crate::dialects::parse::tokenizer_config::DialectTokenizerConfig;
use crate::types::TextRange;
use crate::{OreqlString, OreqlSyntaxKind};
use oreql_utils::{ByteMap, ByteSet, TrieMap};

use super::super::ParserContext;
use super::{PeekMode, PeekResult};

/// Config passed to JSONPath tokenizer methods on [`ParserContext`].
pub struct JsonPathTokenizeConfig {
  pub single_byte_tokens: &'static ByteMap<OreqlSyntaxKind>,
  pub operators: &'static TrieMap<u8, OreqlSyntaxKind>,
  pub string_escape_bytes: &'static ByteSet,
  pub identifier_escape_bytes: &'static ByteSet,
}

impl Default for JsonPathTokenizeConfig {
  fn default() -> Self {
    static CONFIG: std::sync::LazyLock<DialectTokenizerConfig> =
      std::sync::LazyLock::new(DialectTokenizerConfig::default);
    Self::from_dialect(&CONFIG)
  }
}

impl JsonPathTokenizeConfig {
  #[inline]
  pub fn from_dialect(config: &'static DialectTokenizerConfig) -> Self {
    Self {
      single_byte_tokens: &config.json_path_single_byte_tokens,
      operators: &config.json_path_operators,
      string_escape_bytes: &config.json_path_string_escape_bytes,
      identifier_escape_bytes: &config.json_path_identifier_escape_bytes,
    }
  }
}

impl ParserContext<'_> {
  /// Peek the next JSONPath token without consuming it
  #[inline]
  pub fn peek_next_json_path_token<D: DialectParser>(
    &mut self,
    config: &JsonPathTokenizeConfig,
  ) -> &PeekResult {
    self.peek_nth_json_path_token::<D>(0, config)
  }

  /// Peek the `n`-th JSONPath token ahead (0-indexed) without consuming it
  #[inline]
  pub fn peek_nth_json_path_token<D: DialectParser>(
    &mut self,
    n: usize,
    config: &JsonPathTokenizeConfig,
  ) -> &PeekResult {
    while self.peek_cache.for_mode(PeekMode::JsonPath).len() <= n {
      let saved_offset = self.current_byte_offset;
      let saved_delimiter = self.active_delimiter;

      let scan_offset = match self.peek_cache.for_mode(PeekMode::JsonPath).back() {
        Some(last) => last.string.end_byte_offset as usize,
        None => saved_offset,
      };
      self.current_byte_offset = scan_offset;

      let diagnostics_before = self.diagnostics.len();
      let (kind, string) = self.scan_next_json_path_token::<D>(config);
      let diagnostic = if self.diagnostics.len() > diagnostics_before {
        self.diagnostics.pop()
      } else {
        None
      };

      self.current_byte_offset = saved_offset;
      self.active_delimiter = saved_delimiter;

      self
        .peek_cache
        .for_mode(PeekMode::JsonPath)
        .push_back(PeekResult {
          kind,
          string,
          diagnostic,
          active_delimiter: saved_delimiter,
        });
    }

    &self.peek_cache.for_mode(PeekMode::JsonPath)[n]
  }

  /// Consume and return the next JSONPath token.
  #[inline]
  pub fn eat_next_json_path_token<D: DialectParser>(
    &mut self,
    config: &JsonPathTokenizeConfig,
  ) -> (OreqlSyntaxKind, OreqlString) {
    if let Some(peeked) = self.peek_cache.for_mode(PeekMode::JsonPath).pop_front() {
      self.current_byte_offset = peeked.string.end_byte_offset as usize;
      if let Some(diag) = peeked.diagnostic {
        self.diagnostics.push(diag);
      }
      self.builder.push_token(
        peeked.kind,
        TextRange {
          start_byte_offset: peeked.string.start_byte_offset,
          end_byte_offset: peeked.string.end_byte_offset,
        },
      );
      return (peeked.kind, peeked.string);
    }
    let (kind, string) = self.scan_next_json_path_token::<D>(config);
    self.builder.push_token(
      kind,
      TextRange {
        start_byte_offset: string.start_byte_offset,
        end_byte_offset: string.end_byte_offset,
      },
    );
    (kind, string)
  }

  /// Peek the next non-whitespace JSONPath token without consuming it
  #[inline]
  pub fn peek_next_significant_json_path_token<D: DialectParser>(
    &mut self,
    config: &JsonPathTokenizeConfig,
  ) -> &PeekResult {
    let mut i = 0;
    loop {
      let kind = self.peek_nth_json_path_token::<D>(i, config).kind;
      if kind != OreqlSyntaxKind::Whitespace {
        return &self.peek_cache.for_mode(PeekMode::JsonPath)[i];
      }
      i += 1;
    }
  }

  /// Consume trivia and return the next non-whitespace JSONPath token
  #[inline]
  pub fn eat_next_significant_json_path_token<D: DialectParser>(
    &mut self,
    config: &JsonPathTokenizeConfig,
  ) -> (OreqlSyntaxKind, OreqlString) {
    loop {
      let (kind, string) = self.eat_next_json_path_token::<D>(config);
      if kind != OreqlSyntaxKind::Whitespace {
        return (kind, string);
      }
    }
  }

  pub fn scan_next_json_path_token<D: DialectParser>(
    &mut self,
    config: &JsonPathTokenizeConfig,
  ) -> (OreqlSyntaxKind, OreqlString) {
    let bytes = self.source_bytes();
    let start = self.current_byte_offset;
    if start >= bytes.len() {
      return (
        OreqlSyntaxKind::Eof,
        OreqlString {
          start_byte_offset: start as u32,
          end_byte_offset: start as u32,
        },
      );
    }

    let first = bytes[start];

    if matches!(first, b' ' | b'\t' | b'\n' | b'\r') {
      return D::tokenize_json_path_whitespace(self);
    }

    if first == b'\'' || first == b'"' {
      return D::tokenize_json_path_quoted(self);
    }

    if let Some(tok) = D::tokenize_json_path_operator(self) {
      return tok;
    }

    if let Some(kind) = config.single_byte_tokens.get(first) {
      let end = start + 1;
      self.current_byte_offset = end;
      return (
        kind,
        OreqlString {
          start_byte_offset: start as u32,
          end_byte_offset: end as u32,
        },
      );
    }

    if first.is_ascii_digit() {
      return D::tokenize_json_path_number_lit(self);
    }

    D::tokenize_json_path_identifier(self)
  }

  pub fn tokenize_json_path_whitespace(&mut self) -> (OreqlSyntaxKind, OreqlString) {
    let start = self.current_byte_offset;
    let bytes = self.source_bytes();
    let mut end = start + 1;
    while end < bytes.len() && matches!(bytes[end], b' ' | b'\t' | b'\n' | b'\r') {
      end += 1;
    }
    self.current_byte_offset = end;
    (
      OreqlSyntaxKind::Whitespace,
      OreqlString {
        start_byte_offset: start as u32,
        end_byte_offset: end as u32,
      },
    )
  }

  pub fn tokenize_json_path_quoted(
    &mut self,
    config: &JsonPathTokenizeConfig,
  ) -> (OreqlSyntaxKind, OreqlString) {
    let start = self.current_byte_offset;
    let bytes = self.source_bytes();
    let quote = bytes[start];
    let escapes = if quote == b'\'' {
      config.string_escape_bytes
    } else {
      config.identifier_escape_bytes
    };
    let mut end = start + 1;
    while end < bytes.len() {
      let byte = bytes[end];
      if escapes.contains(byte) && end + 1 < bytes.len() {
        end += 2;
        continue;
      }
      end += 1;
      if byte == quote {
        break;
      }
    }
    self.current_byte_offset = end;
    (
      OreqlSyntaxKind::StringLiteral,
      OreqlString {
        start_byte_offset: start as u32,
        end_byte_offset: end as u32,
      },
    )
  }

  pub fn tokenize_json_path_operator(
    &mut self,
    config: &JsonPathTokenizeConfig,
  ) -> Option<(OreqlSyntaxKind, OreqlString)> {
    let start = self.current_byte_offset;
    let bytes = self.source_bytes();
    let mut best_op = None;
    let mut end = start + 1;
    while end <= bytes.len() {
      if let Some(kind) = config.operators.get(&bytes[start..end]) {
        best_op = Some((kind, end));
        end += 1;
      } else {
        break;
      }
    }
    let (kind, op_end) = best_op?;
    self.current_byte_offset = op_end;
    Some((
      kind,
      OreqlString {
        start_byte_offset: start as u32,
        end_byte_offset: op_end as u32,
      },
    ))
  }

  pub fn tokenize_json_path_number_lit(&mut self) -> (OreqlSyntaxKind, OreqlString) {
    let start = self.current_byte_offset;
    let bytes = self.source_bytes();
    let mut end = start + 1;
    while end < bytes.len() && bytes[end].is_ascii_digit() {
      end += 1;
    }
    self.current_byte_offset = end;
    (
      OreqlSyntaxKind::NumberLiteral,
      OreqlString {
        start_byte_offset: start as u32,
        end_byte_offset: end as u32,
      },
    )
  }

  pub fn tokenize_json_path_identifier(
    &mut self,
    config: &JsonPathTokenizeConfig,
  ) -> (OreqlSyntaxKind, OreqlString) {
    let start = self.current_byte_offset;
    let bytes = self.source_bytes();
    let mut end = start + 1;
    while end < bytes.len() {
      let byte = bytes[end];
      if matches!(byte, b' ' | b'\t' | b'\n' | b'\r' | b'\'' | b'"')
        || config.single_byte_tokens.get(byte).is_some()
      {
        break;
      }
      end += 1;
    }
    self.current_byte_offset = end;
    (
      OreqlSyntaxKind::Identifier,
      OreqlString {
        start_byte_offset: start as u32,
        end_byte_offset: end as u32,
      },
    )
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::dialects::parse::DialectParser;
  use crate::types::OreqlStringPool;

  struct TestDialect;
  impl DialectParser for TestDialect {}

  #[test]
  fn json_path_tokenize_basic() {
    let pool = OreqlStringPool::new("$.store.book[0].author");
    let mut ctx = ParserContext::new(&pool);
    let config = JsonPathTokenizeConfig::default();

    let mut tokens = Vec::new();
    loop {
      let (kind, s) = ctx.eat_next_json_path_token::<TestDialect>(&config);
      if kind == OreqlSyntaxKind::Eof {
        break;
      }
      tokens.push((kind, std::str::from_utf8(s.get(&pool)).unwrap().to_string()));
    }

    assert_eq!(
      tokens,
      vec![
        (OreqlSyntaxKind::Dollar, "$".to_string()),
        (OreqlSyntaxKind::Dot, ".".to_string()),
        (OreqlSyntaxKind::Identifier, "store".to_string()),
        (OreqlSyntaxKind::Dot, ".".to_string()),
        (OreqlSyntaxKind::Identifier, "book".to_string()),
        (OreqlSyntaxKind::LBracket, "[".to_string()),
        (OreqlSyntaxKind::NumberLiteral, "0".to_string()),
        (OreqlSyntaxKind::RBracket, "]".to_string()),
        (OreqlSyntaxKind::Dot, ".".to_string()),
        (OreqlSyntaxKind::Identifier, "author".to_string()),
      ]
    );
  }
}
