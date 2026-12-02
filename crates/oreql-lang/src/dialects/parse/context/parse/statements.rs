use crate::OreqlDiagnosticKind;
use crate::OreqlSyntaxKind;
use crate::dialects::parse::DialectParser;
use crate::dialects::parse::DialectParserConfig;
use crate::dialects::parse::context::ParserContext;

impl ParserContext<'_> {
  /// Parse a single SQL statement by peeking its leading token and dispatching
  #[inline]
  pub fn parse_statement<D: DialectParser>(&mut self, config: &DialectParserConfig<D>) {
    let kind = self.peek_next_significant_token::<D>().kind;
    if config.ddl_keywords.contains(kind) {
      match kind {
        OreqlSyntaxKind::KeywordCreate | OreqlSyntaxKind::KeywordReplace => D::parse_create(self),
        OreqlSyntaxKind::KeywordAlter => D::parse_alter(self),
        OreqlSyntaxKind::KeywordDrop => D::parse_drop(self),
        OreqlSyntaxKind::KeywordTruncate => D::parse_truncate(self),
        _ => todo!("parse_ddl_statement"),
      }
    } else if config.dml_keywords.contains(kind) || kind == OreqlSyntaxKind::LParen {
      match kind {
        OreqlSyntaxKind::KeywordInsert => D::parse_insert(self),
        OreqlSyntaxKind::KeywordUpdate => D::parse_update(self),
        OreqlSyntaxKind::KeywordDelete => D::parse_delete(self),
        OreqlSyntaxKind::KeywordMerge => D::parse_merge(self),
        OreqlSyntaxKind::KeywordSelect
        | OreqlSyntaxKind::KeywordWith
        | OreqlSyntaxKind::KeywordValues
        | OreqlSyntaxKind::KeywordFrom
        | OreqlSyntaxKind::LParen => {
          D::parse_dml_query_statement(self);
        }
        _ => todo!("parse_dml_statement"),
      }
    } else if config.dcl_keywords.contains(kind) {
      match kind {
        OreqlSyntaxKind::KeywordGrant => D::parse_grant(self),
        OreqlSyntaxKind::KeywordRevoke => D::parse_revoke(self),
        _ => todo!("parse_dcl_statement"),
      }
    } else if config.tcl_keywords.contains(kind) {
      match kind {
        OreqlSyntaxKind::KeywordBegin => D::parse_begin(self),
        OreqlSyntaxKind::KeywordCommit => D::parse_commit(self),
        OreqlSyntaxKind::KeywordRollback => D::parse_rollback(self),
        _ => todo!("parse_tcl_statement"),
      }
    } else if config.command_keywords.contains(kind) {
      D::parse_expression_or_command_statement(self);
    } else {
      self.synchronize_statement::<D>();
    }
  }

  /// Parse an expression or utility/command statement, e.g `SHOW TABLES` or `1 + 2`
  #[inline]
  pub fn parse_expression_or_command_statement(&mut self) {
    todo!("parse_expression_or_command_statement")
  }

  /// Synchronize past an unexpected statement by consuming tokens into an [`OreqlSyntaxKind::ErrorNode`] until a statement delimiter, `;`, newline, or EOF (respecting balanced `()`, `[]`, and `{}`), and emit an [`OreqlDiagnosticKind::ExpectedStatement`] error
  pub(crate) fn synchronize_statement<D: DialectParser>(&mut self) {
    let first = self.peek_next_significant_token::<D>();
    let start = first.string.start_byte_offset;
    let mut end = first.string.end_byte_offset;
    let mut paren_depth: usize = 0;
    let mut bracket_depth: usize = 0;
    let mut brace_depth: usize = 0;

    self.builder.start_node(OreqlSyntaxKind::ErrorNode);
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
