use crate::OreqlDiagnosticKind;
use crate::OreqlSyntaxKind;
use crate::dialects::parse::DialectParser;
use crate::dialects::parse::context::ParserContext;
use crate::dialects::parse::context::default_parser_config::{
  CommandKeywordsConfig, DclKeywordsConfig, DdlKeywordsConfig, DmlKeywordsConfig, TclKeywordsConfig,
};

impl<D: DialectParser> ParserContext<'_, D> {
  /// Parse a single SQL statement by peeking its leading token and dispatching
  #[inline]
  pub fn parse_statement(&mut self, config: &ParseStatementConfig) {
    let kind = D::peek_next_significant_token(self).kind;
    if config.ddl_keywords.contains(kind) {
      match kind {
        OreqlSyntaxKind::KeywordCreate => D::parse_create(self),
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
      self.synchronize_statement();
    }
  }

  /// Parse an expression or utility/command statement, e.g. `SHOW TABLES` or `1 + 2`
  #[inline]
  pub fn parse_expression_or_command_statement(&mut self) {
    todo!("parse_expression_or_command_statement")
  }

  /// Synchronize past an unexpected statement by consuming tokens until a statement delimiter, `;`, newline, or EOF
  /// (respecting balanced `()`, `[]`, and `{}`), and emit an [`OreqlDiagnosticKind::ExpectedStatement`] error
  fn synchronize_statement(&mut self) {
    let first = D::peek_next_significant_token(self);
    let start = first.string.start_byte_offset;
    let mut end = first.string.end_byte_offset;
    let mut paren_depth: usize = 0;
    let mut bracket_depth: usize = 0;
    let mut brace_depth: usize = 0;

    loop {
      let kind = D::peek_next_token(self).kind;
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
      let (_, text) = D::eat_next_token(self);
      end = text.end_byte_offset;
    }
    self.emit_error(OreqlDiagnosticKind::ExpectedStatement, start, end);
  }
}

#[derive(Clone, Copy)]
pub struct ParseStatementConfig<'a> {
  pub ddl_keywords: &'a DdlKeywordsConfig,
  pub dml_keywords: &'a DmlKeywordsConfig,
  pub dcl_keywords: &'a DclKeywordsConfig,
  pub tcl_keywords: &'a TclKeywordsConfig,
  pub command_keywords: &'a CommandKeywordsConfig,
}

impl Default for ParseStatementConfig<'static> {
  #[inline]
  fn default() -> Self {
    Self {
      ddl_keywords: DdlKeywordsConfig::default(),
      dml_keywords: DmlKeywordsConfig::default(),
      dcl_keywords: DclKeywordsConfig::default(),
      tcl_keywords: TclKeywordsConfig::default(),
      command_keywords: CommandKeywordsConfig::default(),
    }
  }
}
