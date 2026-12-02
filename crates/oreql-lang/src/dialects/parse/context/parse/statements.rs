use crate::OreqlDiagnosticKind;
use crate::OreqlSyntaxKind;
use crate::dialects::parse::DialectParser;
use crate::dialects::parse::context::ParserContext;
use crate::types::SyntaxDispatchTable;

impl ParserContext<'_> {
  /// [Backbone] Parse a single SQL statement by matching its leading token(s) in `statements`
  #[inline]
  pub fn parse_statement<D: DialectParser>(&mut self, statements: &SyntaxDispatchTable) {
    if let Some((entry, _)) = statements.match_prefix::<D>(self)
      && let Some(parse_fn) = entry.parse_fn
    {
      parse_fn(self);
    } else {
      self.synchronize_statement::<D>();
      return;
    }
    // Synchronize any trailing tokens after the statement
    if !matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::Eof | OreqlSyntaxKind::Semicolon | OreqlSyntaxKind::CustomStatementDelimiter
    ) {
      let start = self
        .peek_next_significant_token::<D>()
        .string
        .start_byte_offset;
      let mut end = start;
      self.builder.start_node();
      while !matches!(
        self.next_significant_kind::<D>(),
        OreqlSyntaxKind::Eof
          | OreqlSyntaxKind::Semicolon
          | OreqlSyntaxKind::CustomStatementDelimiter
      ) {
        end = self
          .peek_next_significant_token::<D>()
          .string
          .end_byte_offset;
        self.eat_next_significant_token::<D>();
      }
      self.builder.finish_node(OreqlSyntaxKind::ErrorNode);
      self.emit_error(OreqlDiagnosticKind::UnexpectedToken, start, end);
    }
  }

  /// Parse an expression or utility/command statement, e.g `SHOW TABLES` or `1 + 2`
  #[inline]
  pub fn parse_expression_or_command_statement(&mut self) {
    todo!("parse_expression_or_command_statement")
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
    self.emit_error(OreqlDiagnosticKind::ExpectedStatement, start, end);
  }
}
