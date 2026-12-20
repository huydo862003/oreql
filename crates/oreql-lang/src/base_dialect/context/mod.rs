mod parse;
pub use parse::{
  AnalyzeConfig, ColumnConstraintConfig, ColumnConstraintValue, ColumnGeneratedConstraintConfig,
  CommentConfig, CreateTableConfig, CreateTableSchemaConfig, DataTypeConfig, DeleteConfig,
  DmlQueryConfig, ExpressionConfig, FromTablesConfig, IdentifierConfig, InsertConfig,
  KeyConstraintConfig, KeyConstraintFeatures, KillConfig, LoadConfig, MergeConfig,
  ObjectHandlerConfig, ObjectTargetKind, PragmaConfig, PropertyEqMode, PropertyValueKind,
  SelectConfig, SelectItemConfig, SetConfig, ShowConfig, TableExpressionConfig,
  TablePropertyConfig, UpdateConfig, VacuumConfig, WithClauseConfig, WithStatementConfig,
};
use std::collections::VecDeque;

pub mod tokenize;
pub use tokenize::JsonPathTokenizeConfig;

use super::DialectParser;
use crate::{
  OreqlDiagnostic, OreqlDiagnosticKind, OreqlString, OreqlStringPool, OreqlSyntaxKind,
  OreqlSyntaxTree, SyntaxTreeBuilder, TextRange,
  base_dialect::context::tokenize::{PeekCache, PeekMode},
};

/// Mutable lexer and parser state for a single SQL source buffer
///
/// Parsing methods on `ParserContext` fall into two distinct layers:
/// - **Backbone methods**: structural statement and clause entry points exposed as overrideable hooks on [`DialectParser`]
/// - **Dispatch-table handlers**: leaf parsers wired directly into [`DialectParserConfig`](super::DialectParserConfig) dispatch tables (`SyntaxDispatchTable` / `TrieMap`), not exposed on [`DialectParser`], and organized in dedicated `handlers` submodules
pub struct ParserContext<'a> {
  pub diagnostics: Vec<OreqlDiagnostic>,
  pub builder: SyntaxTreeBuilder,
  string_pool: &'a OreqlStringPool<'a>,

  /* Private lexer state */
  current_byte_offset: usize,
  peek_cache: PeekCache,
  active_delimiter: Option<OreqlString>,
  /* Private parser state */
}

impl<'a> ParserContext<'a> {
  pub fn new(string_pool: &'a OreqlStringPool<'a>) -> Self {
    ParserContext {
      diagnostics: Vec::new(),
      builder: SyntaxTreeBuilder::new(),
      string_pool,

      current_byte_offset: 0,
      peek_cache: PeekCache {
        mode: PeekMode::Sql,
        tokens: VecDeque::new(),
      },
      active_delimiter: None,
    }
  }

  #[inline]
  pub fn set_delimiter(&mut self, delimiter: Option<OreqlString>) {
    self.active_delimiter = delimiter;
    self.peek_cache.tokens.clear();
  }

  /// Current byte offset in the source
  #[inline]
  pub fn byte_offset(&self) -> usize {
    self.current_byte_offset
  }

  /// Source bytes
  #[inline]
  pub fn source_bytes(&self) -> &[u8] {
    self.string_pool.source_text().as_bytes()
  }

  /// Whether we have reached end of source
  #[inline]
  pub fn is_at_end(&self) -> bool {
    self.current_byte_offset >= self.source_bytes().len()
  }

  /// Current byte without advancing
  ///
  /// Returns `None` if at end
  #[inline]
  pub fn peek_byte(&self) -> Option<u8> {
    self.source_bytes().get(self.current_byte_offset).copied()
  }

  /// Byte at offset from current position
  #[inline]
  pub fn peek_byte_at(&self, offset: usize) -> Option<u8> {
    self
      .source_bytes()
      .get(self.current_byte_offset + offset)
      .copied()
  }

  /// Current char without advancing (handles UTF-8)
  #[inline]
  pub fn peek_char(&self) -> Option<char> {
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
  pub fn advance_byte(&mut self) {
    debug_assert!(
      !self.is_at_end(),
      "advance_byte called at end of source"
    );
    self.current_byte_offset += 1;
  }

  /// Advance by N bytes
  ///
  /// INVARIANT: must have at least `count` bytes remaining
  #[inline]
  pub fn advance_bytes(&mut self, count: usize) {
    debug_assert!(
      self.current_byte_offset + count <= self.source_bytes().len(),
      "advance_bytes({count}) would go past end of source"
    );
    self.current_byte_offset += count;
  }

  /// Emit a token of `byte_count` bytes from the current position
  #[inline]
  pub fn emit_token(
    &mut self,
    kind: OreqlSyntaxKind,
    byte_count: usize,
  ) -> (OreqlSyntaxKind, OreqlString) {
    let start = self.current_byte_offset as u32;
    self.advance_bytes(byte_count);
    (
      kind,
      self
        .string_pool
        .create_string(start, self.current_byte_offset as u32),
    )
  }

  /// Advance by one char (1-4 bytes depending on UTF-8 encoding)
  ///
  /// No-op if at end
  #[inline]
  pub fn advance_char(&mut self) {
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
  pub fn eat_next_token<D: DialectParser>(&mut self) -> (OreqlSyntaxKind, OreqlString) {
    if let Some(peeked) = self.peek_cache.for_mode(PeekMode::Sql).pop_front() {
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
    let (kind, string) = D::tokenize_next(self);
    self.builder.push_token(
      kind,
      TextRange {
        start_byte_offset: string.start_byte_offset,
        end_byte_offset: string.end_byte_offset,
      },
    );
    (kind, string)
  }

  /// Consume and push all whitespace tokens (spaces, tabs) to the builder
  #[inline]
  pub fn consume_whitespace<D: DialectParser>(&mut self) {
    while self.peek_next_token::<D>().kind == OreqlSyntaxKind::Whitespace {
      self.eat_next_token::<D>();
    }
  }

  /// Consume and push all trivia tokens (whitespace, newlines, comments) to the builder
  #[inline]
  pub fn consume_trivia<D: DialectParser>(&mut self) {
    while self.peek_next_token::<D>().kind.is_trivia_group() {
      self.eat_next_token::<D>();
    }
  }

  /// Consume trivia, then eat and return the next significant token
  #[inline]
  pub fn eat_next_significant_token<D: DialectParser>(&mut self) -> (OreqlSyntaxKind, OreqlString) {
    self.consume_trivia::<D>();
    self.eat_next_token::<D>()
  }

  /// Consume the next significant token if its kind matches `kind`
  #[inline]
  pub fn eat_if<D: DialectParser>(&mut self, kind: OreqlSyntaxKind) -> bool {
    if self.is_at_significant_kind::<D>(kind) {
      self.eat_next_significant_token::<D>();
      true
    } else {
      false
    }
  }

  /// Consume the next significant token if its kind matches `kind`, otherwise emit `diagnostic` at that token
  #[inline]
  pub fn expect<D: DialectParser>(
    &mut self,
    kind: OreqlSyntaxKind,
    diagnostic: OreqlDiagnosticKind,
  ) -> bool {
    let peek = self.peek_next_significant_token::<D>();
    let peek_kind = peek.kind;
    let start = peek.string.start_byte_offset;
    let end = peek.string.end_byte_offset;
    if peek_kind == kind {
      self.eat_next_significant_token::<D>();
      true
    } else {
      self.emit_error(diagnostic, start, end);
      false
    }
  }

  pub fn parse<D: DialectParser>(mut self) -> OreqlSyntaxTree {
    while !self.is_at_significant_kind::<D>(OreqlSyntaxKind::Eof) {
      D::parse_statement(&mut self);
    }
    self.consume_trivia::<D>();
    self.builder.finish()
  }
}
