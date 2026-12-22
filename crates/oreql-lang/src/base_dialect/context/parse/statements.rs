use crate::OreqlDiagnosticKind;
use crate::OreqlSyntaxKind;
use crate::base_dialect::DialectParser;
use crate::base_dialect::context::ParserContext;
use crate::types::SyntaxDispatchTable;

impl ParserContext<'_> {
  /// [Backbone] Parse a single SQL statement by matching its leading token(s) in `statements`
  #[inline]
  pub fn parse_statement<D: DialectParser>(&mut self, statements: &SyntaxDispatchTable) {
    // Dispatch to the handler matching the leading token(s)
    if let Some((entry, _)) = statements.match_prefix::<D>(self)
      && let Some(parse_fn) = entry.parse_fn
    {
      parse_fn(self);
    } else {
      self.synchronize_statement::<D>();
      return;
    }

    // If the stream is at a statement boundary, we're done
    let config = D::parser_config();
    if config
      .statement_end_tokens
      .contains(self.next_significant_kind::<D>())
    {
      return;
    }

    // Trailing tokens remain after the statement
    // Check if a new statement starts on a new line (implicit statement end)
    let mut saw_newline = self.has_newline_before_next_significant::<D>();
    if saw_newline && statements.match_prefix::<D>(self).is_some() {
      if config
        .statement_end_tokens
        .contains(OreqlSyntaxKind::Newline)
      {
        return;
      }
      let range = self.peek_next_significant_token::<D>().string;
      self.emit_error(
        OreqlDiagnosticKind::ExpectedToken { expected: ";" },
        range.start_byte_offset,
        range.end_byte_offset,
      );
      return;
    }

    // Consume all unexpected trailing tokens into an ErrorNode
    let start = self
      .peek_next_significant_token::<D>()
      .string
      .start_byte_offset;
    let mut end = start;
    let mut paren_depth: usize = 0;
    self.builder.start_node();

    while !config
      .statement_end_tokens
      .contains(self.next_significant_kind::<D>())
    {
      // Stop if a new statement starts on a new line at depth 0
      if paren_depth == 0 && saw_newline && statements.match_prefix::<D>(self).is_some() {
        break;
      }

      let kind = self.next_significant_kind::<D>();
      match kind {
        OreqlSyntaxKind::LParen => paren_depth += 1,
        OreqlSyntaxKind::RParen => paren_depth = paren_depth.saturating_sub(1),
        _ => {}
      }

      end = self
        .peek_next_significant_token::<D>()
        .string
        .end_byte_offset;
      self.eat_next_significant_token::<D>();
      saw_newline = self.has_newline_before_next_significant::<D>();
    }

    self.builder.finish_node(OreqlSyntaxKind::ErrorNode);
    self.emit_error(
      OreqlDiagnosticKind::UnexpectedToken,
      start,
      end,
    );
  }

  /// Return `true` if the next significant token is in `statement_end_tokens`,
  /// or if `Newline` is in `statement_end_tokens` and a new statement begins on a new line
  #[inline]
  pub fn is_at_statement_end<D: DialectParser>(&mut self) -> bool {
    let config = D::parser_config();
    if config
      .statement_end_tokens
      .contains(self.next_significant_kind::<D>())
    {
      return true;
    }
    config
      .statement_end_tokens
      .contains(OreqlSyntaxKind::Newline)
      && self.has_newline_before_next_significant::<D>()
      && config.statements.match_prefix::<D>(self).is_some()
  }

  /// Synchronize any trailing tokens inside a statement until `statement_end_tokens` or a new statement on a new line
  #[inline]
  pub(crate) fn synchronize_statement_trailing_tokens<D: DialectParser>(&mut self) {
    let config = D::parser_config();
    if config
      .statement_end_tokens
      .contains(self.next_significant_kind::<D>())
    {
      return;
    }
    if self.has_newline_before_next_significant::<D>()
      && config.statements.match_prefix::<D>(self).is_some()
    {
      return;
    }
    self.synchronize_until::<D>(
      OreqlDiagnosticKind::UnexpectedToken,
      |kind| config.statement_end_tokens.contains(kind),
    );
  }

  /// Return whether a `Newline` trivia token appears before the next significant token
  #[inline]
  pub(crate) fn has_newline_before_next_significant<D: DialectParser>(&mut self) -> bool {
    let mut index = 0usize;
    loop {
      let kind = self.peek_nth_token::<D>(index).kind;
      if kind == OreqlSyntaxKind::Newline {
        return true;
      }
      if !kind.is_trivia_group() {
        return false;
      }
      index += 1;
    }
  }

  /// Parse an expression or utility/command statement (SHOW, EXECUTE, FETCH, COMMAND, etc)
  ///
  /// Parses a single bare expression as the statement body
  #[inline]
  pub fn parse_expression_or_command_statement<D: DialectParser>(&mut self) {
    D::parse_expression(self);
  }

  /// Synchronize past an unexpected statement by consuming tokens into an [`OreqlSyntaxKind::ErrorNode`] until a statement delimiter, `;`, newline, or EOF (respecting balanced `()`, `[]`, and `{}`), and emit an [`OreqlDiagnosticKind::ExpectedStatement`] error
  #[inline]
  pub(crate) fn synchronize_statement<D: DialectParser>(&mut self) {
    let first = self.peek_next_significant_token::<D>();
    let start = first.string.start_byte_offset;
    let mut end = first.string.end_byte_offset;
    let mut paren_depth: usize = 0;
    let mut bracket_depth: usize = 0;
    let mut brace_depth: usize = 0;

    self.builder.start_node();
    loop {
      let kind = self.peek_next_token::<D>().kind;
      if matches!(
        kind,
        OreqlSyntaxKind::CustomStatementDelimiter
          | OreqlSyntaxKind::CustomBatchDelimiter
          | OreqlSyntaxKind::Semicolon
          | OreqlSyntaxKind::Eof
      ) {
        break;
      }
      if kind == OreqlSyntaxKind::Newline
        && paren_depth == 0
        && bracket_depth == 0
        && brace_depth == 0
      {
        break;
      }
      match kind {
        OreqlSyntaxKind::LParen => paren_depth += 1,
        OreqlSyntaxKind::RParen => paren_depth = paren_depth.saturating_sub(1),
        OreqlSyntaxKind::LBracket => bracket_depth += 1,
        OreqlSyntaxKind::RBracket => bracket_depth = bracket_depth.saturating_sub(1),
        OreqlSyntaxKind::LBrace => brace_depth += 1,
        OreqlSyntaxKind::RBrace => brace_depth = brace_depth.saturating_sub(1),
        _ => {}
      }
      let (_, text) = self.eat_next_token::<D>();
      end = text.end_byte_offset;
    }
    self.builder.finish_node(OreqlSyntaxKind::ErrorNode);
    self.emit_error(
      OreqlDiagnosticKind::ExpectedStatement,
      start,
      end,
    );
  }
}
