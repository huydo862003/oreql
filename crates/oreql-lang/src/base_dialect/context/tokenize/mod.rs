mod json_path;

use crate::OreqlDiagnostic;
use crate::{OreqlDiagnosticKind, OreqlString, OreqlSyntaxKind};
use std::collections::VecDeque;

use super::super::DialectParser;
use super::ParserContext;
use crate::base_dialect::tokenizer_config::DialectTokenizerConfig;
use crate::types::DelimiterPair;
use oreql_utils::{ByteSet, TrieMap, TrieResult};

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
pub(in crate::base_dialect::context) enum PeekMode {
  Sql,
  JsonPath,
}

pub(in crate::base_dialect::context) struct PeekCache {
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
}

struct SequenceMismatch {
  matched_count: usize,
  start_byte_offset: u32,
  end_byte_offset: u32,
}

impl ParserContext<'_> {
  /// Peek the next token without consuming it
  #[inline]
  pub fn peek_next_token<D: DialectParser>(&mut self) -> &PeekResult {
    self.peek_nth_token::<D>(0)
  }

  /// Peek the `n`-th token ahead (0-indexed) without consuming it
  #[inline]
  pub fn peek_nth_token<D: DialectParser>(&mut self, n: usize) -> &PeekResult {
    // Fill the peek cache up to the requested index
    while self.peek_cache.for_mode(PeekMode::Sql).len() <= n {
      // Save current state so we can restore after scanning
      let saved_offset = self.current_byte_offset;
      let saved_delimiter = self.active_delimiter;

      // Resume scanning from the end of the last peeked token (or current position)
      let (scan_offset, scan_delimiter) = match self.peek_cache.for_mode(PeekMode::Sql).back() {
        Some(last) => (
          last.string.end_byte_offset as usize,
          last.active_delimiter,
        ),
        None => (saved_offset, saved_delimiter),
      };
      self.current_byte_offset = scan_offset;
      self.active_delimiter = scan_delimiter;

      // Scan one token, capturing any diagnostic it emits
      let diagnostics_before = self.diagnostics.len();
      let (kind, string) = D::tokenize_next(self);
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

  /// Peek the `n`-th significant (non-trivia) token ahead (0-indexed) without consuming it
  #[inline]
  pub fn peek_nth_significant_token<D: DialectParser>(&mut self, n: usize) -> &PeekResult {
    let mut index = 0;
    let mut seen = 0;
    loop {
      let kind = self.peek_nth_token::<D>(index).kind;
      if !kind.is_trivia_group() {
        if seen == n || kind == OreqlSyntaxKind::Eof {
          return self.peek_nth_token::<D>(index);
        }
        seen += 1;
      }
      index += 1;
    }
  }

  /// Raw peek-buffer index of the `n`-th significant (non-trivia) token ahead (0-indexed)
  ///
  /// Returns the raw index suitable for passing to `peek_nth_token` or `match_prefix_from`
  /// At EOF the returned index points to the EOF token
  #[inline]
  pub fn get_token_index_of_nth_significant<D: DialectParser>(&mut self, n: usize) -> usize {
    let mut index = 0;
    let mut seen = 0;
    loop {
      let kind = self.peek_nth_token::<D>(index).kind;
      if !kind.is_trivia_group() {
        if seen == n || kind == OreqlSyntaxKind::Eof {
          return index;
        }
        seen += 1;
      }
      index += 1;
    }
  }

  /// Peek past any leading trivia to the next significant token without consuming it
  #[inline]
  pub fn peek_next_significant_token<D: DialectParser>(&mut self) -> &PeekResult {
    self.peek_nth_significant_token::<D>(0)
  }

  /// Kind of the next significant (non-trivia) token without consuming it
  #[inline]
  pub fn next_significant_kind<D: DialectParser>(&mut self) -> OreqlSyntaxKind {
    self.peek_next_significant_token::<D>().kind
  }

  /// Return whether the next significant token has kind `kind`
  #[inline]
  pub fn is_at_significant_kind<D: DialectParser>(&mut self, kind: OreqlSyntaxKind) -> bool {
    self.next_significant_kind::<D>() == kind
  }

  /// If the next significant token is `DGt` (`>>`), split it in the peek cache into two `Gt` tokens
  pub(in crate::base_dialect::context) fn split_next_dgt<D: DialectParser>(&mut self) {
    self.consume_trivia::<D>();
    if self.peek_next_token::<D>().kind == OreqlSyntaxKind::DGt
      && let Some(front) = self.peek_cache.for_mode(PeekMode::Sql).pop_front()
    {
      let start = front.string.start_byte_offset;
      let end = front.string.end_byte_offset;
      if end - start == 2 {
        let second = PeekResult {
          kind: OreqlSyntaxKind::Gt,
          string: self.string_pool.create_string(start + 1, end),
          diagnostic: None,
          active_delimiter: front.active_delimiter,
        };
        let first = PeekResult {
          kind: OreqlSyntaxKind::Gt,
          string: self.string_pool.create_string(start, start + 1),
          diagnostic: front.diagnostic,
          active_delimiter: front.active_delimiter,
        };
        let queue = self.peek_cache.for_mode(PeekMode::Sql);
        queue.push_front(second);
        queue.push_front(first);
      } else {
        self.peek_cache.for_mode(PeekMode::Sql).push_front(front);
      }
    }
  }

  /// Return whether the upcoming significant tokens match `sequence` in order
  #[inline]
  pub fn matches_significant_sequence<D: DialectParser>(
    &mut self,
    sequence: &[OreqlSyntaxKind],
  ) -> bool {
    self.find_sequence_mismatch::<D>(sequence).is_none()
  }

  /// Consume a sequence of significant tokens matching `sequence` in order
  /// On mismatch, consumes the matched prefix, optionally emits `diagnostic` on the first mismatching token, and returns `false`
  #[inline]
  pub fn eat_significant_sequence<D: DialectParser>(
    &mut self,
    sequence: &[OreqlSyntaxKind],
    diagnostic: Option<OreqlDiagnosticKind>,
  ) -> bool {
    if let Some(mismatch) = self.find_sequence_mismatch::<D>(sequence) {
      for _ in 0..mismatch.matched_count {
        self.eat_next_significant_token::<D>();
      }
      if let Some(diag) = diagnostic {
        self.emit_error(
          diag,
          mismatch.start_byte_offset,
          mismatch.end_byte_offset,
        );
      }
      false
    } else {
      for _ in sequence {
        self.eat_next_significant_token::<D>();
      }
      true
    }
  }

  /// Return `None` if `sequence` matches, or `Some(SequenceMismatch)` for the first mismatching token
  #[inline]
  fn find_sequence_mismatch<D: DialectParser>(
    &mut self,
    sequence: &[OreqlSyntaxKind],
  ) -> Option<SequenceMismatch> {
    let mut index = 0;
    for (matched_count, &expected) in sequence.iter().enumerate() {
      while self.peek_nth_token::<D>(index).kind.is_trivia_group() {
        index += 1;
      }
      let peek = self.peek_nth_token::<D>(index);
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
  pub fn tokenize_next<D: DialectParser>(
    &mut self,
    config: &DialectTokenizerConfig<D>,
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
      return D::tokenize_whitespace(self);
    }

    if byte == b'\n' || byte == b'\r' {
      return D::tokenize_newline(self);
    }

    /* Active dynamic statement delimiter (e.g `//` after `DELIMITER //`) */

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

    /* Static statement & batch delimiters */

    if let Some(token) = self.try_match_configured_delimiter(
      config.statement_delimiters,
      OreqlSyntaxKind::CustomStatementDelimiter,
    ) {
      return token;
    }

    if let Some(token) = self.try_match_configured_delimiter(
      config.batch_delimiters,
      OreqlSyntaxKind::CustomBatchDelimiter,
    ) {
      return token;
    }

    /* Dynamic delimiter directive (e.g `DELIMITER //`, `SET SQLTERMINATOR !`, `--#SET TERMINATOR @`) */

    if let Some(words) = config.dynamic_delimiter_directive
      && let Some(&first_word) = words.first()
      && let Some(&first_byte) = first_word.as_bytes().first()
      && byte.eq_ignore_ascii_case(&first_byte)
      && let Some(token) = self.try_match_dynamic_delimiter_directive(words)
    {
      return token;
    }

    /* Comments (inline, block, hint, jinja) */

    {
      let remaining = &self.source_bytes()[self.current_byte_offset..];
      if config
        .inline_comment_starts
        .iter()
        .any(|start| remaining.starts_with(start.as_bytes()))
      {
        return D::tokenize_inline_comment(
          self,
          &TokenizeInlineCommentConfig {
            start_patterns: config.inline_comment_starts,
          },
        );
      }

      if let Some(&(open, close)) = config
        .block_comment_delimiters
        .iter()
        .find(|&&(open, _)| remaining.starts_with(open.as_bytes()))
      {
        return D::tokenize_block_comment(
          self,
          &TokenizeBlockCommentConfig {
            open: open.as_bytes(),
            close: close.as_bytes(),
            nested: config.nested_block_comments,
          },
        );
      }
    }

    /* String literals */

    if config.string_quotes.iter().any(|&(open, _)| {
      self.source_bytes()[self.current_byte_offset..].starts_with(open.as_bytes())
    }) {
      return D::tokenize_string_lit(
        self,
        &TokenizeStringConfig {
          quotes: config.string_quotes,
          escape_bytes: &config.string_escape_bytes,
        },
      );
    }

    /* Quoted identifiers ("name", `name`, [name]) */

    if config.identifier_quotes.iter().any(|&(open, _)| {
      self.source_bytes()[self.current_byte_offset..].starts_with(open.as_bytes())
    }) {
      return D::tokenize_quoted_identifier(
        self,
        &TokenizeQuotedIdentifierConfig {
          quotes: config.identifier_quotes,
          escape_bytes: &config.identifier_escape_bytes,
        },
      );
    }

    /* Number literals (including 0x hex, 0b binary) */

    if byte.is_ascii_digit() {
      return D::tokenize_number_lit(self);
    }

    /* Prefixed strings (b'...', x'...', N'...', etc) then identifier/keyword */

    if byte.is_ascii_alphabetic() {
      let saved = self.current_byte_offset;
      if let Some(result) = D::tokenize_prefixed_string(
        self,
        &TokenizePrefixedStringConfig {
          bit_strings: config.bit_string_delimiters,
          hex_strings: config.hex_string_delimiters,
          byte_strings: config.byte_string_delimiters,
          raw_strings: config.raw_string_delimiters,
          national_strings: config.national_string_delimiters,
          unicode_strings: config.unicode_string_delimiters,
          string_escape_bytes: &config.string_escape_bytes,
          byte_string_escape_bytes: &config.byte_string_escape_bytes,
          are_escapes_allowed_in_raw_strings: &config.are_escapes_allowed_in_raw_strings,
        },
      ) {
        return result;
      }
      /* Restore offset in case dialect override partially consumed */
      self.current_byte_offset = saved;
      return D::tokenize_identifier_or_keyword(
        self,
        &TokenizeIdentifierConfig {
          keywords: &config.keywords,
          inline_comment_starts: config.inline_comment_starts,
          block_comment_delimiters: config.block_comment_delimiters,
        },
      );
    }

    if byte == b'_' {
      return D::tokenize_identifier_or_keyword(
        self,
        &TokenizeIdentifierConfig {
          keywords: &config.keywords,
          inline_comment_starts: config.inline_comment_starts,
          block_comment_delimiters: config.block_comment_delimiters,
        },
      );
    }

    /* Heredoc / dollar-quoted strings */

    {
      let remaining = &self.source_bytes()[self.current_byte_offset..];
      if let Some(&(open, close)) = config
        .heredoc_delimiters
        .iter()
        .find(|&&(open, _)| remaining.starts_with(open.as_bytes()))
        && let Some(result) = D::tokenize_heredoc_string(
          self,
          &TokenizeHeredocStringConfig {
            open,
            close,
            tag_is_identifier: config.heredoc_tag_is_identifier,
            fallback_kind: config.heredoc_fallback_kind,
          },
        )
      {
        return result;
      }
    }

    /* Operators (multi-char first, then single-byte punctuation) */

    if let Some(result) = D::tokenize_operator(
      self,
      &TokenizeOperatorConfig {
        operators: &config.operators,
      },
    ) {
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
      return D::tokenize_variable(
        self,
        &TokenizeVariableConfig {
          allowed_bytes: &config.variable_allowed_bytes,
        },
      );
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
        /* No valid hex digits: fall back to identifier (e.g 0xZZ) */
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
        /* No valid binary digits: fall back to identifier (e.g 0bXX) */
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

    // Try compound keywords: if first word is a prefix, try extending with spaces + more words (e.g GROUP BY, ORDER BY, PRIMARY KEY)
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

    (
      kind,
      self.string_pool.create_string(start, best_end),
    )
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
  pub fn tokenize_block_comment(
    &mut self,
    config: &TokenizeBlockCommentConfig<'_>,
  ) -> (OreqlSyntaxKind, OreqlString) {
    if config.nested {
      self.tokenize_nested_block_comment(config)
    } else {
      self.tokenize_flat_block_comment(config)
    }
  }

  pub fn tokenize_flat_block_comment(
    &mut self,
    config: &TokenizeBlockCommentConfig<'_>,
  ) -> (OreqlSyntaxKind, OreqlString) {
    let open = config.open;
    let close = config.close;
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
    config: &TokenizeBlockCommentConfig<'_>,
  ) -> (OreqlSyntaxKind, OreqlString) {
    let open = config.open;
    let close = config.close;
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

    let (kind, length) = operators.longest_prefix(remaining)?;
    self.advance_bytes(length);
    Some((
      kind,
      self
        .string_pool
        .create_string(start, self.current_byte_offset as u32),
    ))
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

    let delimiter_sets: &[(
      &[DelimiterPair],
      OreqlSyntaxKind,
      &ByteSet,
    )] = &[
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

  /// Scan a tagged heredoc string like `$tag$body$tag$` or `$$body$$`
  pub fn tokenize_heredoc_string(
    &mut self,
    config: &TokenizeHeredocStringConfig<'_>,
  ) -> Option<(OreqlSyntaxKind, OreqlString)> {
    let open = config.open;
    let close = config.close;
    let tag_is_identifier = config.tag_is_identifier;
    let fallback_kind = config.fallback_kind;

    debug_assert!(!open.is_empty() && !close.is_empty());

    let start = self.current_byte_offset as u32;
    let close_bytes = close.as_bytes();
    let close_len = close_bytes.len();

    // Advance past the opening delimiter
    self.advance_bytes(open.len());

    // Read tag: empty if remaining starts with close delimiter, otherwise scan until close
    let tag_start = self.current_byte_offset;
    let at_close = self.source_bytes()[self.current_byte_offset..].starts_with(close_bytes);
    if at_close {
      // Empty tag (e.g `$$`)
      self.advance_bytes(close_len);
    } else {
      // Scan tag characters until closing delimiter
      loop {
        if self.is_at_end() {
          // EOF before tag closes, emit fallback for the open delimiter
          self.current_byte_offset = start as usize;
          self.advance_bytes(open.len());
          return Some((
            fallback_kind,
            self
              .string_pool
              .create_string(start, self.current_byte_offset as u32),
          ));
        }

        let remaining = &self.source_bytes()[self.current_byte_offset..];
        if remaining.starts_with(close_bytes) {
          // Validate tag if required
          if tag_is_identifier {
            let tag_text = &self.source_bytes()[tag_start..self.current_byte_offset];
            let valid = !tag_text.is_empty()
              && tag_text
                .iter()
                .all(|byte| byte.is_ascii_alphanumeric() || *byte == b'_');
            if !valid {
              self.current_byte_offset = start as usize;
              self.advance_bytes(open.len());
              return Some((
                fallback_kind,
                self
                  .string_pool
                  .create_string(start, self.current_byte_offset as u32),
              ));
            }
          }
          self.advance_bytes(close_len);
          break;
        }

        let byte = self.source_bytes()[self.current_byte_offset];
        if byte.is_ascii_alphanumeric() || byte == b'_' {
          self.advance_byte();
        } else {
          // Invalid tag character, emit fallback
          self.current_byte_offset = start as usize;
          self.advance_bytes(open.len());
          return Some((
            fallback_kind,
            self
              .string_pool
              .create_string(start, self.current_byte_offset as u32),
          ));
        }
      }
    }

    // Build body closing delimiter: close + tag + close
    let tag_text = self.source_bytes()[tag_start..self.current_byte_offset - close_len].to_vec();

    let mut body_close = Vec::with_capacity(close_len + tag_text.len() + close_len);
    body_close.extend_from_slice(close_bytes);
    body_close.extend_from_slice(&tag_text);
    body_close.extend_from_slice(close_bytes);

    // Scan body until closing delimiter
    self.scan_until_delimiter(
      &body_close,
      &ByteSet::new(),
      OreqlDiagnosticKind::UnterminatedStringLiteral {
        expected: String::from_utf8_lossy(&body_close).into_owned(),
      },
    );

    Some((
      OreqlSyntaxKind::HeredocString,
      self
        .string_pool
        .create_string(start, self.current_byte_offset as u32),
    ))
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
  /// INVARIANT: the opening pattern (e.g `--`) must already be consumed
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
  /// INVARIANT: the opening delimiter (e.g `/*`) must already be consumed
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
  pub(in crate::base_dialect) fn skip_trivia(&mut self, config: &SkipTriviaConfig) {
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
          // Check delimiter first (handling doubled-delimiter self-escape like `''` or `""`)
          if delimiter_len == 1 && byte == delimiter[0] {
            self.advance_byte();
            if escape_bytes.contains(byte) && self.peek_byte() == Some(byte) {
              self.advance_byte();
              continue;
            }
            return;
          } else if delimiter_len > 1 {
            let remaining = &self.source_bytes()[(self.current_byte_offset)..];
            if remaining.starts_with(delimiter) {
              self.advance_bytes(delimiter_len);
              return;
            }
          }

          // Check non-delimiter escape (e.g `\` in `'it\'s'`)
          if escape_bytes.contains(byte) {
            self.advance_byte();
            if self.peek_byte().is_some() {
              self.advance_byte();
            }
            continue;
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

  /// Try to match a configured static delimiter string (word-bounded & case-insensitive if it ends with an identifier char)
  fn try_match_configured_delimiter(
    &mut self,
    delimiters: &[&str],
    kind: OreqlSyntaxKind,
  ) -> Option<(OreqlSyntaxKind, OreqlString)> {
    let start = self.current_byte_offset as u32;
    for &delim in delimiters {
      let delim_bytes = delim.as_bytes();
      let is_word = delim_bytes
        .last()
        .is_some_and(|byte| byte.is_ascii_alphanumeric() || *byte == b'_');
      let matched = if is_word {
        self.eat_case_insensitive_word(delim)
      } else if self.source_bytes()[self.current_byte_offset..].starts_with(delim_bytes) {
        self.current_byte_offset += delim_bytes.len();
        true
      } else {
        false
      };
      if matched {
        return Some((
          kind,
          self
            .string_pool
            .create_string(start, self.current_byte_offset as u32),
        ));
      }
    }
    None
  }

  /// Try to match a dynamic delimiter directive (e.g `DELIMITER //` or `SET SQLTERMINATOR !`)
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
      self.string_pool.create_string(
        delimiter_start as u32,
        self.current_byte_offset as u32,
      )
    });

    Some((
      OreqlSyntaxKind::DelimiterLine,
      self.string_pool.create_string(
        saved_offset as u32,
        self.current_byte_offset as u32,
      ),
    ))
  }
}

/// Config for scanning identifiers and keywords
pub struct TokenizeIdentifierConfig<'a> {
  pub keywords: &'a TrieMap<u8, OreqlSyntaxKind>,
  pub inline_comment_starts: &'a [&'a str],
  pub block_comment_delimiters: &'a [DelimiterPair],
}

/// Config for scanning quoted string literals
pub struct TokenizeStringConfig<'a> {
  pub quotes: &'a [DelimiterPair],
  pub escape_bytes: &'a ByteSet,
}

/// Config for scanning quoted identifiers
pub struct TokenizeQuotedIdentifierConfig<'a> {
  pub quotes: &'a [DelimiterPair],
  pub escape_bytes: &'a ByteSet,
}

/// Config for scanning prefixed strings (bit, hex, raw, etc)
pub struct TokenizePrefixedStringConfig<'a> {
  pub bit_strings: &'a [DelimiterPair],
  pub hex_strings: &'a [DelimiterPair],
  pub byte_strings: &'a [DelimiterPair],
  pub raw_strings: &'a [DelimiterPair],
  pub national_strings: &'a [DelimiterPair],
  pub unicode_strings: &'a [DelimiterPair],
  pub string_escape_bytes: &'a ByteSet,
  pub byte_string_escape_bytes: &'a ByteSet,
  pub are_escapes_allowed_in_raw_strings: &'a bool,
}

/// Config for scanning inline comments
pub struct TokenizeInlineCommentConfig<'a> {
  pub start_patterns: &'a [&'a str],
}

/// Config for scanning operators
pub struct TokenizeOperatorConfig<'a> {
  pub operators: &'a TrieMap<u8, OreqlSyntaxKind>,
}

/// Config for scanning variables
pub struct TokenizeVariableConfig<'a> {
  pub allowed_bytes: &'a ByteSet,
}

/// Config for scanning heredoc / dollar-quoted strings
pub struct TokenizeHeredocStringConfig<'a> {
  pub open: &'a str,
  pub close: &'a str,
  pub tag_is_identifier: bool,
  pub fallback_kind: OreqlSyntaxKind,
}

/// Config for scanning block comments
pub struct TokenizeBlockCommentConfig<'a> {
  pub open: &'a [u8],
  pub close: &'a [u8],
  pub nested: bool,
}

/// Config for skipping trivia
pub struct SkipTriviaConfig<'a> {
  pub inline_comment_starts: &'a [&'a str],
  pub block_comment_delimiters: &'a [DelimiterPair],
}
