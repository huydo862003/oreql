mod parse;
pub use parse::{
  CreateTableConfig, CreateTablePostAliasConfig, CreateTablePostBodyConfig,
  CreateTablePostNameConfig, CreateTablePostSchemaConfig, CreateTablePostfixModifierConfig,
  CreateTablePrefixModifierConfig, CreateTableSchemaConfig,
};
pub mod tokenize;
pub use tokenize::JsonPathTokenizeConfig;

use super::DialectParser;
use crate::{
  OreqlDiagnostic, OreqlDiagnosticKind, OreqlString, OreqlStringPool, OreqlSyntaxKind, SyntaxTree,
  SyntaxTreeBuilder, TextRange,
  dialects::parse::{TokenizeConfig, context::tokenize::PeekResult},
};
use oreql_utils::ByteSet;
use std::collections::VecDeque;

/// Per-statement parse state, reset at each statement boundary
pub(crate) enum ParseStatementState {
  None,
  CreateTable { seen_conflicts: ByteSet },
}

pub struct ParserContext<'a> {
  pub diagnostics: Vec<OreqlDiagnostic>,
  string_pool: &'a OreqlStringPool<'a>,
  pub builder: SyntaxTreeBuilder,
  current_byte_offset: usize,
  peeked_tokens: VecDeque<PeekResult>,
  active_delimiter: Option<OreqlString>,
  statement_state: ParseStatementState,
}

impl<'a> ParserContext<'a> {
  pub fn new(string_pool: &'a OreqlStringPool<'a>) -> Self {
    ParserContext {
      string_pool,
      builder: SyntaxTreeBuilder::new(),
      diagnostics: Vec::new(),
      current_byte_offset: 0,
      peeked_tokens: VecDeque::new(),
      active_delimiter: None,
      statement_state: ParseStatementState::None,
    }
  }

  #[inline]
  pub(crate) fn begin_statement_state(&mut self, state: ParseStatementState) {
    self.statement_state = state;
  }

  #[inline]
  pub(crate) fn end_statement_state(&mut self) {
    self.statement_state = ParseStatementState::None;
  }

  /// Source bytes
  #[inline]
  pub(crate) fn source_bytes(&self) -> &[u8] {
    self.string_pool.source_text().as_bytes()
  }

  /// Whether we have reached end of source
  #[inline]
  pub(crate) fn is_at_end(&self) -> bool {
    self.current_byte_offset >= self.source_bytes().len()
  }

  /// Current byte without advancing
  ///
  /// Returns `None` if at end
  #[inline]
  pub(crate) fn peek_byte(&self) -> Option<u8> {
    self.source_bytes().get(self.current_byte_offset).copied()
  }

  /// Byte at offset from current position
  #[inline]
  pub(crate) fn peek_byte_at(&self, offset: usize) -> Option<u8> {
    self
      .source_bytes()
      .get(self.current_byte_offset + offset)
      .copied()
  }

  /// Current char without advancing (handles UTF-8)
  #[inline]
  pub(crate) fn peek_char(&self) -> Option<char> {
    let bytes = self.source_bytes();
    if self.current_byte_offset >= bytes.len() {
      return None;
    }
    let remaining = &bytes[self.current_byte_offset..];
    // Safety: source is valid UTF-8 (from &str)
    let remaining_str = unsafe { core::str::from_utf8_unchecked(remaining) };
    remaining_str.chars().next()
  }

  /// Advance by one byte
  ///
  /// INVARIANT: must not be at end
  #[inline]
  pub(crate) fn advance_byte(&mut self) {
    debug_assert!(!self.is_at_end(), "advance_byte called at end of source");
    self.current_byte_offset += 1;
  }

  /// Advance by N bytes
  ///
  /// INVARIANT: must have at least `count` bytes remaining
  #[inline]
  pub(crate) fn advance_bytes(&mut self, count: usize) {
    debug_assert!(
      self.current_byte_offset + count <= self.source_bytes().len(),
      "advance_bytes({count}) would go past end of source"
    );
    self.current_byte_offset += count;
  }

  /// Advance by one char (1-4 bytes depending on UTF-8 encoding)
  ///
  /// No-op if at end
  #[inline]
  pub(crate) fn advance_char(&mut self) {
    if let Some(character) = self.peek_char() {
      self.current_byte_offset += character.len_utf8();
    }
  }

  /// Emit a diagnostic error
  pub(crate) fn emit_error(&mut self, kind: OreqlDiagnosticKind, start: u32, end: u32) {
    self.diagnostics.push(OreqlDiagnostic::error(
      kind,
      TextRange {
        start_byte_offset: start,
        end_byte_offset: end,
      },
    ));
  }

  /// Consume the next token (from the peek cache if available, otherwise scanning), pushing to builder
  #[inline]
  pub fn eat_next_token<D: DialectParser>(
    &mut self,
    config: &TokenizeConfig,
  ) -> (OreqlSyntaxKind, OreqlString) {
    if let Some(peeked) = self.peeked_tokens.pop_front() {
      self.current_byte_offset = peeked.string.end_byte_offset as usize;
      self.active_delimiter = peeked.active_delimiter;
      if let Some(diagnostic) = peeked.diagnostic {
        self.diagnostics.push(diagnostic);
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
    let (kind, string) = self.scan_next_token::<D>(config);
    self.builder.push_token(
      kind,
      crate::TextRange {
        start_byte_offset: string.start_byte_offset,
        end_byte_offset: string.end_byte_offset,
      },
    );
    (kind, string)
  }

  /// Consume and push all whitespace tokens (spaces, tabs) to the builder
  #[inline]
  pub fn consume_whitespace<D: DialectParser>(&mut self, config: &TokenizeConfig) {
    while self.peek_next_token::<D>(config).kind == crate::OreqlSyntaxKind::Whitespace {
      self.eat_next_token::<D>(config);
    }
  }

  /// Consume and push all trivia tokens (whitespace, newlines, comments) to the builder
  #[inline]
  pub fn consume_trivia<D: DialectParser>(&mut self, config: &TokenizeConfig) {
    while self.peek_next_token::<D>(config).kind.is_trivia_group() {
      self.eat_next_token::<D>(config);
    }
  }

  /// Consume trivia, then eat and return the next significant token
  #[inline]
  pub fn eat_next_significant_token<D: DialectParser>(
    &mut self,
    config: &TokenizeConfig,
  ) -> (OreqlSyntaxKind, OreqlString) {
    self.consume_trivia::<D>(config);
    self.eat_next_token::<D>(config)
  }

  pub fn parse<D: DialectParser>(mut self) -> SyntaxTree {
    while D::peek_next_significant_token(&mut self).kind != OreqlSyntaxKind::Eof {
      D::parse_statement(&mut self);
    }
    D::consume_trivia(&mut self);
    self.builder.finish()
  }
}
