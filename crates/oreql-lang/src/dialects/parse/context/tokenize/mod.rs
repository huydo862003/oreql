mod json_path;
#[cfg(test)]
mod tests;

use crate::OreqlDiagnostic;
use crate::{OreqlDiagnosticKind, OreqlString, OreqlSyntaxKind};
use std::collections::VecDeque;

use super::super::DialectParser;
use super::ParserContext;
use crate::dialects::parse::tokenizer_config::DialectTokenizerConfig;
use crate::types::DelimiterPair;
use oreql_utils::{ByteMap, ByteSet, TrieMap, TrieResult};

pub use json_path::JsonPathTokenizeConfig;

/// Result of peeking a token, holds diagnostics and delimiter state for replay
#[derive(Clone)]
pub struct PeekResult {
  pub kind: OreqlSyntaxKind,
  pub string: OreqlString,
  pub diagnostic: Option<OreqlDiagnostic>,
  pub active_delimiter: Option<OreqlString>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(in crate::dialects::parse::context) enum PeekMode {
  Sql,
  JsonPath,
}

pub(in crate::dialects::parse::context) struct PeekCache {
  pub mode: PeekMode,
  pub tokens: VecDeque<PeekResult>,
}

impl PeekCache {
  #[inline]
  pub fn for_mode(&mut self, mode: PeekMode) -> &mut VecDeque<PeekResult> {
    if self.mode != mode {
      self.tokens.clear();
      self.mode = mode;
    }
    &mut self.tokens
  }

  #[cfg(test)]
  #[inline]
  pub fn len(&self) -> usize {
    self.tokens.len()
  }

  #[cfg(test)]
  #[inline]
  pub fn is_empty(&self) -> bool {
    self.tokens.is_empty()
  }
}

struct SequenceMismatch {
  matched_count: usize,
  start_byte_offset: u32,
  end_byte_offset: u32,
}

impl ParserContext<'_> {
  /// Peek the next token without consuming it
  #[inline]
  pub fn peek_next_token<D: DialectParser>(&mut self, config: &TokenizeConfig) -> &PeekResult {
    self.peek_nth_token::<D>(0, config)
  }

  /// Peek the `n`-th token ahead (0-indexed) without consuming it
  #[inline]
  pub fn peek_nth_token<D: DialectParser>(
    &mut self,
    n: usize,
    config: &TokenizeConfig,
  ) -> &PeekResult {
    // Fill the peek cache up to the requested index
    while self.peek_cache.for_mode(PeekMode::Sql).len() <= n {
      // Save current state so we can restore after scanning
      let saved_offset = self.current_byte_offset;
      let saved_delimiter = self.active_delimiter;

      // Resume scanning from the end of the last peeked token (or current position)
      let (scan_offset, scan_delimiter) = match self.peek_cache.for_mode(PeekMode::Sql).back() {
        Some(last) => (last.string.end_byte_offset as usize, last.active_delimiter),
        None => (saved_offset, saved_delimiter),
      };
      self.current_byte_offset = scan_offset;
      self.active_delimiter = scan_delimiter;

      // Scan one token, capturing any diagnostic it emits
      let diagnostics_before = self.diagnostics.len();
      let (kind, string) = self.scan_next_token::<D>(config);
      let diagnostic = if self.diagnostics.len() > diagnostics_before {
        let diagnostic = self.diagnostics.pop();
        self.diagnostics.truncate(diagnostics_before);
        diagnostic
      } else {
        None
      };

      // Capture delimiter state after scan (may have changed)
      let active_delimiter = self.active_delimiter;

      // Restore the parser state to before the scan
      self.current_byte_offset = saved_offset;
      self.active_delimiter = saved_delimiter;

      self
        .peek_cache
        .for_mode(PeekMode::Sql)
        .push_back(PeekResult {
          kind,
          string,
          diagnostic,
          active_delimiter,
        });
    }

    &self.peek_cache.for_mode(PeekMode::Sql)[n]
  }

  /// Peek past any leading trivia to the next significant token without consuming it
  #[allow(dead_code)]
  #[inline]
  pub fn peek_next_significant_token<D: DialectParser>(
    &mut self,
    config: &TokenizeConfig,
  ) -> &PeekResult {
    let mut index = 0;
    while self
      .peek_nth_token::<D>(index, config)
      .kind
      .is_trivia_group()
    {
      index += 1;
    }
    self.peek_nth_token::<D>(index, config)
  }

  /// Peek ahead to check whether the upcoming significant tokens match `sequence` in order
  #[inline]
  pub fn peek_significant_sequence<D: DialectParser>(
    &mut self,
    sequence: &[OreqlSyntaxKind],
    config: &TokenizeConfig,
  ) -> bool {
    self.find_sequence_mismatch::<D>(sequence, config).is_none()
  }

  /// Consume a sequence of significant tokens matching `sequence` in order
  /// On mismatch, consumes the matched prefix, optionally emits `diagnostic` on the first mismatching token, and returns `false`
  #[inline]
  pub fn eat_significant_sequence<D: DialectParser>(
    &mut self,
    sequence: &[OreqlSyntaxKind],
    config: &TokenizeConfig,
    diagnostic: Option<OreqlDiagnosticKind>,
  ) -> bool {
    if let Some(mismatch) = self.find_sequence_mismatch::<D>(sequence, config) {
      for _ in 0..mismatch.matched_count {
        self.eat_next_significant_token::<D>(config);
      }
      if let Some(diag) = diagnostic {
        self.emit_error(diag, mismatch.start_byte_offset, mismatch.end_byte_offset);
      }
      false
    } else {
      for _ in sequence {
        self.eat_next_significant_token::<D>(config);
      }
      true
    }
  }

  /// Return `None` if `sequence` matches, or `Some(SequenceMismatch)` for the first mismatching token
  #[inline]
  fn find_sequence_mismatch<D: DialectParser>(
    &mut self,
    sequence: &[OreqlSyntaxKind],
    config: &TokenizeConfig,
  ) -> Option<SequenceMismatch> {
    let mut index = 0;
    for (matched_count, &expected) in sequence.iter().enumerate() {
      while self
        .peek_nth_token::<D>(index, config)
        .kind
        .is_trivia_group()
      {
        index += 1;
      }
      let peek = self.peek_nth_token::<D>(index, config);
      if peek.kind != expected {
        return Some(SequenceMismatch {
          matched_count,
          start_byte_offset: peek.string.start_byte_offset,
          end_byte_offset: peek.string.end_byte_offset,
        });
      }
      index += 1;
    }
    None
  }

  /// Raw scan: advances offset, emits diagnostics, returns token
  ///
  /// INVARIANT: This does NOT push to builder
  #[inline]
  pub(in crate::dialects::parse::context) fn scan_next_token<D: DialectParser>(
    &mut self,
    config: &TokenizeConfig,
  ) -> (OreqlSyntaxKind, OreqlString) {
    if self.is_at_end() {
      let offset = self.current_byte_offset as u32;
      return (
        OreqlSyntaxKind::Eof,
        self.string_pool.create_string(offset, offset),
      );
    }

    let byte = self.peek_byte().unwrap();

    /* Trivia */

    if byte == b' ' || byte == b'\t' {
      return self.tokenize_whitespace();
    }

    if byte == b'\n' || byte == b'\r' {
      return self.tokenize_newline();
    }

    /* Active dynamic statement delimiter (e.g. `//` after `DELIMITER //`) */

    if let Some(delimiter) = self.active_delimiter {
      let bytes = self.source_bytes();
      let delimiter_bytes = delimiter.get(self.string_pool);
      if bytes[self.current_byte_offset..].starts_with(delimiter_bytes) {
        let start = self.current_byte_offset as u32;
        self.current_byte_offset += delimiter_bytes.len();
        let end = self.current_byte_offset as u32;
        return (
          OreqlSyntaxKind::CustomStatementDelimiter,
          self.string_pool.create_string(start, end),
        );
      }
    }

    /* Dynamic delimiter directive (e.g. `DELIMITER //`, `SET SQLTERMINATOR !`, `--#SET TERMINATOR @`) */

    if let Some(words) = config.dynamic_delimiter_directive
      && let Some(&first_word) = words.first()
      && let Some(&first_byte) = first_word.as_bytes().first()
      && byte.eq_ignore_ascii_case(&first_byte)
      && let Some(tok) = self.try_match_dynamic_delimiter_directive(words)
    {
      return tok;
    }

    /* Comments (inline, block, hint, jinja) */

    if byte == b'-' && self.peek_byte_at(1) == Some(b'-') {
      return D::tokenize_inline_comment(self);
    }

    if byte == b'/' && self.peek_byte_at(1) == Some(b'*') {
      return D::tokenize_block_comment(self, b"/*", b"*/");
    }

    if byte == b'{' && self.peek_byte_at(1) == Some(b'#') {
      return D::tokenize_block_comment(self, b"{#", b"#}");
    }

    /* String literals */

    if byte == b'\'' {
      return D::tokenize_string_lit(self);
    }

    /* Quoted identifiers ("name", `name`, [name]) */

    if byte == b'"' || byte == b'`' || byte == b'[' {
      return D::tokenize_quoted_identifier(self);
    }

    /* K::Number literals (including 0x hex, 0b binary) */

    if byte.is_ascii_digit() {
      return D::tokenize_number_lit(self);
    }

    /* Prefixed strings (b'...', x'...', N'...', etc) then identifier/keyword */

    if byte.is_ascii_alphabetic() {
      let saved = self.current_byte_offset;
      if let Some(result) = D::tokenize_prefixed_string(self) {
        return result;
      }
      /* Restore offset in case dialect override partially consumed */
      self.current_byte_offset = saved;
      return D::tokenize_identifier_or_keyword(self);
    }

    if byte == b'_' {
      return D::tokenize_identifier_or_keyword(self);
    }

    /* Operators (multi-char first, then single-byte punctuation) */

    if let Some(result) = D::tokenize_operator(self) {
      return result;
    }

    if let Some(kind) = config.single_byte_tokens.get(byte) {
      let start = self.current_byte_offset as u32;
      self.advance_byte();
      return (
        kind,
        self
          .string_pool
          .create_string(start, self.current_byte_offset as u32),
      );
    }

    /* Variable (unrecognized ASCII non-whitespace runs) */

    if byte.is_ascii() && !byte.is_ascii_whitespace() {
      return D::tokenize_variable(self);
    }

    /* Unknown character (non-ASCII or unrecognized whitespace) */

    let start = self.current_byte_offset as u32;
    self.advance_char();
    (
      OreqlSyntaxKind::Error,
      self
        .string_pool
        .create_string(start, self.current_byte_offset as u32),
    )
  }

  /// Scan whitespace (spaces, tabs)
  ///
  /// INVARIANT: current byte must be ' ' or '\t'
  #[inline]
  pub fn tokenize_whitespace(&mut self) -> (OreqlSyntaxKind, OreqlString) {
    debug_assert!(
      matches!(self.peek_byte(), Some(b' ' | b'\t')),
      "whitespace() called but current byte is not whitespace"
    );

    let start = self.current_byte_offset as u32;
    while let Some(byte) = self.peek_byte() {
      if byte == b' ' || byte == b'\t' {
        self.advance_byte();
      } else {
        break;
      }
    }
    (
      OreqlSyntaxKind::Whitespace,
      self
        .string_pool
        .create_string(start, self.current_byte_offset as u32),
    )
  }

  /// Scan newline (\n or \r\n)
  ///
  /// INVARIANT: current byte must be '\n' or '\r'
  #[inline]
  pub fn tokenize_newline(&mut self) -> (OreqlSyntaxKind, OreqlString) {
    debug_assert!(
      matches!(self.peek_byte(), Some(b'\n' | b'\r')),
      "newline() called but current byte is not a newline"
    );
    let start = self.current_byte_offset as u32;
    if self.peek_byte() == Some(b'\r') {
      self.advance_byte();
      if self.peek_byte() == Some(b'\n') {
        self.advance_byte();
      }
    } else {
      self.advance_byte();
    }
    (
      OreqlSyntaxKind::Newline,
      self
        .string_pool
        .create_string(start, self.current_byte_offset as u32),
    )
  }

  /// Scan a numeric literal (integer, decimal, scientific)
  ///
  /// INVARIANT: current byte must be an ASCII digit
  #[inline]
  pub fn tokenize_number_lit(&mut self) -> (OreqlSyntaxKind, OreqlString) {
    debug_assert!(
      self.peek_byte().is_some_and(|byte| byte.is_ascii_digit()),
      "number() called but current byte is not a digit"
    );
    let start = self.current_byte_offset as u32;

    /* 0x hex literal */
    if self.peek_byte() == Some(b'0') {
      let next = self.peek_byte_at(1);
      if next == Some(b'x') || next == Some(b'X') {
        self.advance_bytes(2);
        while self
          .peek_byte()
          .is_some_and(|byte| byte.is_ascii_hexdigit())
        {
          self.advance_byte();
        }
        /* No valid hex digits: fall back to identifier (e.g. 0xZZ) */
        let kind = if self.current_byte_offset as u32 == start + 2 {
          OreqlSyntaxKind::Identifier
        } else {
          OreqlSyntaxKind::HexString
        };
        return (
          kind,
          self
            .string_pool
            .create_string(start, self.current_byte_offset as u32),
        );
      }

      /* 0b binary literal */
      if next == Some(b'b') || next == Some(b'B') {
        self.advance_bytes(2);
        while self
          .peek_byte()
          .is_some_and(|byte| byte == b'0' || byte == b'1')
        {
          self.advance_byte();
        }
        /* No valid binary digits: fall back to identifier (e.g. 0bXX) */
        let kind = if self.current_byte_offset as u32 == start + 2 {
          OreqlSyntaxKind::Identifier
        } else {
          OreqlSyntaxKind::BitString
        };
        return (
          kind,
          self
            .string_pool
            .create_string(start, self.current_byte_offset as u32),
        );
      }
    }

    /* Decimal integer part */
    while self
      .peek_byte()
      .is_some_and(|byte| byte.is_ascii_digit() || byte == b'_')
    {
      self.advance_byte();
    }

    /* Decimal point */
    if self.peek_byte() == Some(b'.')
      && self
        .peek_byte_at(1)
        .is_some_and(|byte| byte.is_ascii_digit())
    {
      self.advance_byte();
      while self
        .peek_byte()
        .is_some_and(|byte| byte.is_ascii_digit() || byte == b'_')
      {
        self.advance_byte();
      }
    }

    /* Scientific notation */
    if self
      .peek_byte()
      .is_some_and(|byte| byte == b'e' || byte == b'E')
    {
      self.advance_byte();
      if self
        .peek_byte()
        .is_some_and(|byte| byte == b'+' || byte == b'-')
      {
        self.advance_byte();
      }
      if !self.peek_byte().is_some_and(|byte| byte.is_ascii_digit()) {
        self.emit_error(
          OreqlDiagnosticKind::ExpectedDigitsAfterExponent,
          start,
          self.current_byte_offset as u32,
        );
      }
      while self.peek_byte().is_some_and(|byte| byte.is_ascii_digit()) {
        self.advance_byte();
      }
    }

    (
      OreqlSyntaxKind::Number,
      self
        .string_pool
        .create_string(start, self.current_byte_offset as u32),
    )
  }

  /// Scan an identifier or keyword
  ///
  /// INVARIANT: current byte must be ASCII alphabetic or '_'
  #[inline]
  pub fn tokenize_identifier_or_keyword(
    &mut self,
    config: &TokenizeIdentifierConfig,
  ) -> (OreqlSyntaxKind, OreqlString) {
    let keywords = config.keywords;
    debug_assert!(
      self
        .peek_byte()
        .is_some_and(|byte| byte.is_ascii_alphabetic() || byte == b'_'),
      "identifier_or_keyword() called but current byte is not alphabetic or '_'"
    );
    let start = self.current_byte_offset as u32;

    // Scan the first word
    while self
      .peek_byte()
      .is_some_and(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
    {
      self.advance_byte();
    }

    let first_word_end = self.current_byte_offset as u32;
    let first_word = &self.source_bytes()[(start as usize)..(first_word_end as usize)];

    // Build uppercase for keyword lookup
    let mut upper_buf = [0u8; 128];
    if first_word.len() > upper_buf.len() {
      return (
        OreqlSyntaxKind::Identifier,
        self.string_pool.create_string(start, first_word_end),
      );
    }

    let mut upper_len = first_word.len();
    for (index, &byte) in first_word.iter().enumerate() {
      upper_buf[index] = byte.to_ascii_uppercase();
    }

    // Try compound keywords: if first word is a prefix, try extending with spaces + more words (e.g. GROUP BY, ORDER BY, PRIMARY KEY)
    let mut best_kind = keywords.get(&upper_buf[..upper_len]);
    let mut best_end = first_word_end;

    loop {
      self.skip_trivia(&SkipTriviaConfig {
        inline_comment_starts: config.inline_comment_starts,
        block_comment_delimiters: config.block_comment_delimiters,
      });

      // Must have a next word
      if !self
        .peek_byte()
        .is_some_and(|byte| byte.is_ascii_alphabetic() || byte == b'_')
      {
        break;
      }

      // Append normalized space
      if upper_len >= upper_buf.len() {
        break;
      }
      upper_buf[upper_len] = b' ';
      upper_len += 1;

      // Scan next word
      let word_start = self.current_byte_offset;
      while self
        .peek_byte()
        .is_some_and(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
      {
        self.advance_byte();
      }

      let word = &self.source_bytes()[word_start..self.current_byte_offset];
      if upper_len + word.len() > upper_buf.len() {
        break;
      }
      for (index, &byte) in word.iter().enumerate() {
        upper_buf[upper_len + index] = byte.to_ascii_uppercase();
      }
      upper_len += word.len();

      // Check if the extended text is a keyword or prefix
      match keywords.lookup(&upper_buf[..upper_len]) {
        TrieResult::Found(kind) => {
          best_kind = Some(kind);
          best_end = self.current_byte_offset as u32;
        }
        TrieResult::Prefix => {
          // Keep going, might be a longer compound keyword
        }
        TrieResult::NotFound => break,
      }
    }

    // Restore to best match position
    self.current_byte_offset = best_end as usize;
    let kind = best_kind.unwrap_or(OreqlSyntaxKind::Identifier);

    (kind, self.string_pool.create_string(start, best_end))
  }

  /// Scan a quoted string literal
  ///
  /// INVARIANT: current bytes must match an opening quote from config
  #[inline]
  pub fn tokenize_string_lit(
    &mut self,
    config: &TokenizeStringConfig,
  ) -> (OreqlSyntaxKind, OreqlString) {
    let start = self.current_byte_offset as u32;
    let source = self.source_bytes();
    let remaining = &source[(start as usize)..];

    for &(open, close) in config.quotes.iter() {
      if remaining.starts_with(open.as_bytes()) {
        self.advance_bytes(open.len());
        self.scan_until_delimiter(
          close.as_bytes(),
          config.escape_bytes,
          OreqlDiagnosticKind::UnterminatedStringLiteral {
            expected: close.to_string(),
          },
        );
        return (
          OreqlSyntaxKind::String,
          self
            .string_pool
            .create_string(start, self.current_byte_offset as u32),
        );
      }
    }

    debug_assert!(
      false,
      "tokenize_string_lit() called but current bytes do not match any quote pattern"
    );

    self.advance_byte();
    (
      OreqlSyntaxKind::Error,
      self
        .string_pool
        .create_string(start, self.current_byte_offset as u32),
    )
  }

  /// Scan a quoted identifier ("name", `name`, [name])
  ///
  /// INVARIANT: current bytes must match an opening identifier quote from config
  #[inline]
  pub fn tokenize_quoted_identifier(
    &mut self,
    config: &TokenizeQuotedIdentifierConfig,
  ) -> (OreqlSyntaxKind, OreqlString) {
    let start = self.current_byte_offset as u32;
    let source = self.source_bytes();
    let remaining = &source[(start as usize)..];

    for &(open, close) in config.quotes.iter() {
      if remaining.starts_with(open.as_bytes()) {
        self.advance_bytes(open.len());
        self.scan_until_delimiter(
          close.as_bytes(),
          config.escape_bytes,
          OreqlDiagnosticKind::UnterminatedQuotedIdentifier {
            expected: close.to_string(),
          },
        );
        return (
          OreqlSyntaxKind::Identifier,
          self
            .string_pool
            .create_string(start, self.current_byte_offset as u32),
        );
      }
    }

    debug_assert!(
      false,
      "tokenize_quoted_identifier() called but current bytes do not match any identifier quote pattern"
    );
    self.advance_byte();
    (
      OreqlSyntaxKind::Error,
      self
        .string_pool
        .create_string(start, self.current_byte_offset as u32),
    )
  }

  /// Scan an inline comment (-- to end of line)
  ///
  /// INVARIANT: current bytes must match a start pattern from config
  #[inline]
  pub fn tokenize_inline_comment(
    &mut self,
    config: &TokenizeInlineCommentConfig,
  ) -> (OreqlSyntaxKind, OreqlString) {
    let start_patterns = config.start_patterns;
    let start = self.current_byte_offset as u32;
    let source = self.source_bytes();
    let remaining = &source[(start as usize)..];
    debug_assert!(
      start_patterns
        .iter()
        .any(|pattern| remaining.starts_with(pattern.as_bytes())),
      "tokenize_inline_comment() called but current bytes do not match any start pattern"
    );

    for &pattern in start_patterns.iter() {
      if remaining.starts_with(pattern.as_bytes()) {
        self.advance_bytes(pattern.len());
        self.scan_past_inline_comment();
        return (
          OreqlSyntaxKind::LineComment,
          self
            .string_pool
            .create_string(start, self.current_byte_offset as u32),
        );
      }
    }

    self.advance_byte();
    (
      OreqlSyntaxKind::Error,
      self
        .string_pool
        .create_string(start, self.current_byte_offset as u32),
    )
  }

  /// Scan a block comment without nesting
  ///
  /// INVARIANT: current bytes must match `open`
  #[inline]
  pub fn tokenize_flat_block_comment(
    &mut self,
    open: &[u8],
    close: &[u8],
  ) -> (OreqlSyntaxKind, OreqlString) {
    debug_assert!(
      self.source_bytes()[self.current_byte_offset..].starts_with(open),
      "tokenize_flat_block_comment() called but current bytes do not match open delimiter"
    );
    let start = self.current_byte_offset as u32;
    self.advance_bytes(open.len());

    loop {
      if self.is_at_end() {
        self.emit_error(
          OreqlDiagnosticKind::UnterminatedBlockComment {
            expected: String::from_utf8_lossy(close).into_owned(),
          },
          start,
          self.current_byte_offset as u32,
        );
        break;
      }
      let remaining = &self.source_bytes()[self.current_byte_offset..];
      if remaining.starts_with(close) {
        self.advance_bytes(close.len());
        break;
      }
      self.advance_byte();
    }

    (
      OreqlSyntaxKind::BlockComment,
      self
        .string_pool
        .create_string(start, self.current_byte_offset as u32),
    )
  }

  /// Scan a block comment with nesting support
  ///
  /// INVARIANT: current bytes must match `open`
  #[inline]
  pub fn tokenize_nested_block_comment(
    &mut self,
    open: &[u8],
    close: &[u8],
  ) -> (OreqlSyntaxKind, OreqlString) {
    debug_assert!(
      self.source_bytes()[self.current_byte_offset..].starts_with(open),
      "tokenize_nested_block_comment() called but current bytes do not match open delimiter"
    );
    let start = self.current_byte_offset as u32;
    self.advance_bytes(open.len());
    let terminated = self.scan_past_nested_block_comment(open, close);
    if !terminated {
      self.emit_error(
        OreqlDiagnosticKind::UnterminatedBlockComment {
          expected: String::from_utf8_lossy(close).into_owned(),
        },
        start,
        self.current_byte_offset as u32,
      );
    }

    (
      OreqlSyntaxKind::BlockComment,
      self
        .string_pool
        .create_string(start, self.current_byte_offset as u32),
    )
  }

  /// Scan a multi-character operator using the trie
  #[inline]
  pub fn tokenize_operator(
    &mut self,
    config: &TokenizeOperatorConfig,
  ) -> Option<(OreqlSyntaxKind, OreqlString)> {
    let operators = config.operators;
    let start = self.current_byte_offset as u32;
    let source = self.source_bytes();
    let remaining = &source[(start as usize)..];

    // Find the longest matching operator
    let mut best_kind = None;
    let mut best_length = 0usize;
    let mut node_index = 0usize;

    for (position, &byte) in remaining.iter().enumerate() {
      match operators.step(node_index, byte) {
        Some(next) => {
          node_index = next;
          if let Some(kind) = operators.value_at(node_index) {
            best_kind = Some(kind);
            best_length = position + 1;
          }
        }
        None => break,
      }
    }

    if let Some(kind) = best_kind {
      self.advance_bytes(best_length);
      Some((
        kind,
        self
          .string_pool
          .create_string(start, self.current_byte_offset as u32),
      ))
    } else {
      None
    }
  }

  /// Scan a prefixed string (bit, hex, raw, etc)
  ///
  /// INVARIANT: current byte must be ASCII alphabetic
  #[inline]
  pub fn tokenize_prefixed_string(
    &mut self,
    config: &TokenizePrefixedStringConfig,
  ) -> Option<(OreqlSyntaxKind, OreqlString)> {
    debug_assert!(
      self
        .peek_byte()
        .is_some_and(|byte| byte.is_ascii_alphabetic()),
      "tokenize_prefixed_string() called but current byte is not ASCII alphabetic"
    );
    let raw_escape_bytes = if *config.are_escapes_allowed_in_raw_strings {
      config.string_escape_bytes as &ByteSet
    } else {
      &ByteSet::new()
    };
    let start = self.current_byte_offset as u32;
    let source = self.source_bytes();
    let remaining = &source[(start as usize)..];

    let delimiter_sets: &[(&[DelimiterPair], OreqlSyntaxKind, &ByteSet)] = &[
      (
        config.bit_strings,
        OreqlSyntaxKind::BitString,
        config.string_escape_bytes,
      ),
      (
        config.hex_strings,
        OreqlSyntaxKind::HexString,
        config.string_escape_bytes,
      ),
      (
        config.byte_strings,
        OreqlSyntaxKind::ByteString,
        config.byte_string_escape_bytes,
      ),
      (
        config.raw_strings,
        OreqlSyntaxKind::RawString,
        raw_escape_bytes,
      ),
      (
        config.national_strings,
        OreqlSyntaxKind::NationalString,
        config.string_escape_bytes,
      ),
      (
        config.unicode_strings,
        OreqlSyntaxKind::UnicodeString,
        config.string_escape_bytes,
      ),
      (
        config.heredoc_strings,
        OreqlSyntaxKind::HeredocString,
        &ByteSet::new(),
      ),
    ];

    for &(delimiters, kind, escape_bytes) in delimiter_sets {
      for &(open, close) in delimiters {
        if remaining.starts_with(open.as_bytes()) {
          self.advance_bytes(open.len());
          if !close.is_empty() {
            self.scan_until_delimiter(
              close.as_bytes(),
              escape_bytes,
              OreqlDiagnosticKind::UnterminatedStringLiteral {
                expected: close.to_string(),
              },
            );
          }
          return Some((
            kind,
            self
              .string_pool
              .create_string(start, self.current_byte_offset as u32),
          ));
        }
      }
    }

    None
  }

  /// Scan a variable name (@var, $var, etc)
  ///
  /// INVARIANT: current byte must be consumable (alphanumeric, '_', or in allowed_bytes) and must consume at least one byte
  #[inline]
  pub fn tokenize_variable(
    &mut self,
    config: &TokenizeVariableConfig,
  ) -> (OreqlSyntaxKind, OreqlString) {
    let allowed_bytes = config.allowed_bytes;
    debug_assert!(
      self
        .peek_byte()
        .is_some_and(|byte| byte.is_ascii_alphanumeric()
          || byte == b'_'
          || allowed_bytes.contains(byte)),
      "tokenize_variable() called but current byte is not consumable"
    );
    let start = self.current_byte_offset as u32;

    while let Some(byte) = self.peek_byte() {
      if byte.is_ascii_alphanumeric() || byte == b'_' || allowed_bytes.contains(byte) {
        self.advance_byte();
      } else {
        break;
      }
    }

    debug_assert!(
      self.current_byte_offset as u32 > start,
      "tokenize_variable() consumed zero bytes"
    );

    (
      OreqlSyntaxKind::Variable,
      self
        .string_pool
        .create_string(start, self.current_byte_offset as u32),
    )
  }

  /// Advance past an inline comment body (everything until end of line)
  ///
  /// INVARIANT: the opening pattern (e.g. `--`) must already be consumed
  #[inline]
  fn scan_past_inline_comment(&mut self) {
    while let Some(byte) = self.peek_byte() {
      if byte == b'\n' || byte == b'\r' {
        break;
      }
      self.advance_byte();
    }
  }

  /// Advance past a nested block comment body
  ///
  /// Returns `true` if the closing delimiter was found, `false` if EOF
  ///
  /// INVARIANT: the opening delimiter (e.g. `/*`) must already be consumed
  #[inline]
  fn scan_past_nested_block_comment(&mut self, open: &[u8], close: &[u8]) -> bool {
    let mut depth = 1u32;
    loop {
      if self.is_at_end() {
        return false;
      }
      let at_open = self.source_bytes()[self.current_byte_offset..].starts_with(open);
      if at_open {
        self.advance_bytes(open.len());
        depth += 1;
        continue;
      }
      let at_close = self.source_bytes()[self.current_byte_offset..].starts_with(close);
      if at_close {
        self.advance_bytes(close.len());
        depth -= 1;
        if depth == 0 {
          return true;
        }
        continue;
      }
      self.advance_byte();
    }
  }

  /// Skip trivia bytes (whitespace, newlines, comments) without producing tokens
  #[inline]
  pub(in crate::dialects::parse) fn skip_trivia(&mut self, config: &SkipTriviaConfig) {
    let inline_comment_starts = config.inline_comment_starts;
    let block_comment_delimiters = config.block_comment_delimiters;
    loop {
      match self.peek_byte() {
        Some(b' ' | b'\t' | b'\n') => self.advance_byte(),
        Some(b'\r') => {
          self.advance_byte();
          if self.peek_byte() == Some(b'\n') {
            self.advance_byte();
          }
        }
        Some(_) => {
          let remaining = &self.source_bytes()[self.current_byte_offset..];
          let mut matched_len = 0usize;

          for &pattern in inline_comment_starts.iter() {
            if remaining.starts_with(pattern.as_bytes()) {
              matched_len = pattern.len();
              break;
            }
          }

          if matched_len > 0 {
            self.advance_bytes(matched_len);
            self.scan_past_inline_comment();
            continue;
          }

          for &(open, close) in block_comment_delimiters.iter() {
            if remaining.starts_with(open.as_bytes()) {
              matched_len = open.len();
              self.advance_bytes(matched_len);
              self.scan_past_nested_block_comment(open.as_bytes(), close.as_bytes());
              break;
            }
          }

          if matched_len == 0 {
            break;
          }
        }
        None => break,
      }
    }
  }

  /// Scan until a closing delimiter, handling escape bytes
  ///
  /// Emits the given diagnostic if EOF is reached before the delimiter
  ///
  /// INVARIANT: delimiter must not be empty
  #[inline]
  fn scan_until_delimiter(
    &mut self,
    delimiter: &[u8],
    escape_bytes: &ByteSet,
    unterminated_diagnostic: OreqlDiagnosticKind,
  ) {
    debug_assert!(
      !delimiter.is_empty(),
      "scan_until_delimiter() called with empty delimiter"
    );
    let start = self.current_byte_offset as u32;
    let delimiter_len = delimiter.len();

    loop {
      match self.peek_byte() {
        None => {
          self.emit_error(
            unterminated_diagnostic,
            start,
            self.current_byte_offset as u32,
          );
          break;
        }
        Some(byte) => {
          // Check escape
          if escape_bytes.contains(byte) {
            self.advance_byte();
            if self.peek_byte().is_some() {
              self.advance_byte();
            }
            continue;
          }

          // Check delimiter
          if delimiter_len == 1 {
            if byte == delimiter[0] {
              self.advance_byte();
              return;
            }
          } else {
            let remaining = &self.source_bytes()[(self.current_byte_offset)..];
            if remaining.starts_with(delimiter) {
              self.advance_bytes(delimiter_len);
              return;
            }
          }

          self.advance_byte();
        }
      }
    }
  }

  /// Consume `word` (case-insensitive) if followed by a non-identifier boundary
  fn eat_case_insensitive_word(&mut self, word: &str) -> bool {
    let bytes = self.source_bytes();
    let remaining_bytes = &bytes[self.current_byte_offset..];
    let Some(prefix) = remaining_bytes.get(..word.len()) else {
      return false;
    };
    if !prefix.eq_ignore_ascii_case(word.as_bytes()) {
      return false;
    }
    let after = self.current_byte_offset + word.len();
    if bytes
      .get(after)
      .is_some_and(|byte| byte.is_ascii_alphanumeric() || *byte == b'_')
    {
      return false;
    }
    self.current_byte_offset = after;
    true
  }

  /// Try to match a dynamic delimiter directive (e.g. `DELIMITER //` or `SET SQLTERMINATOR !`)
  fn try_match_dynamic_delimiter_directive(
    &mut self,
    words: &[&str],
  ) -> Option<(OreqlSyntaxKind, OreqlString)> {
    let saved_offset = self.current_byte_offset;

    for word in words {
      if !self.eat_case_insensitive_word(word) {
        self.current_byte_offset = saved_offset;
        return None;
      }
      while matches!(self.peek_byte(), Some(b' ' | b'\t')) {
        self.tokenize_whitespace();
      }
    }

    let delimiter_start = self.current_byte_offset;
    while self
      .peek_byte()
      .is_some_and(|byte| !matches!(byte, b' ' | b'\t' | b'\n' | b'\r'))
    {
      self.advance_byte();
    }

    if self.current_byte_offset == delimiter_start {
      self.current_byte_offset = saved_offset;
      return None;
    }

    let delimiter = &self.source_bytes()[delimiter_start..self.current_byte_offset];
    self.active_delimiter = (delimiter != b";").then(|| {
      self
        .string_pool
        .create_string(delimiter_start as u32, self.current_byte_offset as u32)
    });

    Some((
      OreqlSyntaxKind::DelimiterLine,
      self
        .string_pool
        .create_string(saved_offset as u32, self.current_byte_offset as u32),
    ))
  }
}

/// Config for the main token dispatch
pub struct TokenizeConfig {
  pub single_byte_tokens: &'static ByteMap<OreqlSyntaxKind>,
  pub operators: &'static TrieMap<u8, OreqlSyntaxKind>,
  pub keywords: &'static TrieMap<u8, OreqlSyntaxKind>,
  pub dynamic_delimiter_directive: Option<&'static [&'static str]>,
}

impl Default for TokenizeConfig {
  fn default() -> Self {
    static CONFIG: std::sync::LazyLock<DialectTokenizerConfig> =
      std::sync::LazyLock::new(DialectTokenizerConfig::default);
    Self::from_dialect(&CONFIG)
  }
}

impl TokenizeConfig {
  pub fn from_dialect(config: &'static DialectTokenizerConfig) -> Self {
    Self {
      single_byte_tokens: &config.single_byte_tokens,
      operators: &config.operators,
      keywords: &config.keywords,
      dynamic_delimiter_directive: config.dynamic_delimiter_directive,
    }
  }
}

/// Config for scanning identifiers and keywords
pub struct TokenizeIdentifierConfig {
  pub keywords: &'static TrieMap<u8, OreqlSyntaxKind>,
  pub inline_comment_starts: &'static [&'static str],
  pub block_comment_delimiters: &'static [DelimiterPair],
}

/// Config for scanning quoted string literals
pub struct TokenizeStringConfig {
  pub quotes: &'static [DelimiterPair],
  pub escape_bytes: &'static ByteSet,
}

/// Config for scanning quoted identifiers
pub struct TokenizeQuotedIdentifierConfig {
  pub quotes: &'static [DelimiterPair],
  pub escape_bytes: &'static ByteSet,
}

/// Config for scanning prefixed strings (bit, hex, raw, etc)
pub struct TokenizePrefixedStringConfig {
  pub bit_strings: &'static [DelimiterPair],
  pub hex_strings: &'static [DelimiterPair],
  pub byte_strings: &'static [DelimiterPair],
  pub raw_strings: &'static [DelimiterPair],
  pub national_strings: &'static [DelimiterPair],
  pub unicode_strings: &'static [DelimiterPair],
  pub heredoc_strings: &'static [DelimiterPair],
  pub string_escape_bytes: &'static ByteSet,
  pub byte_string_escape_bytes: &'static ByteSet,
  pub are_escapes_allowed_in_raw_strings: &'static bool,
}

/// Config for scanning inline comments
pub struct TokenizeInlineCommentConfig {
  pub start_patterns: &'static [&'static str],
}

/// Config for scanning operators
pub struct TokenizeOperatorConfig {
  pub operators: &'static TrieMap<u8, OreqlSyntaxKind>,
}

/// Config for scanning variables
pub struct TokenizeVariableConfig {
  pub allowed_bytes: &'static ByteSet,
}

/// Config for skipping trivia
pub struct SkipTriviaConfig {
  pub inline_comment_starts: &'static [&'static str],
  pub block_comment_delimiters: &'static [DelimiterPair],
}
