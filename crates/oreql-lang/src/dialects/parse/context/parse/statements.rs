use crate::OreqlSyntaxKind::*;
use crate::dialects::parse::DialectParser;
use crate::dialects::parse::context::ParserContext;

impl<D: DialectParser> ParserContext<'_, D> {
  /// Parse a single SQL statement by peeking its leading token and dispatching.
  #[inline]
  pub fn parse_statement(&mut self) {
    let kind = D::peek_next_significant_token(self).kind;
    match kind {
      // DDL
      KeywordCreate => D::parse_create(self),
      KeywordAlter => D::parse_alter(self),
      KeywordDrop => D::parse_drop(self),
      KeywordTruncate => D::parse_truncate(self),

      // DML
      KeywordInsert => D::parse_insert(self),
      KeywordUpdate => D::parse_update(self),
      KeywordDelete => D::parse_delete(self),
      KeywordMerge => D::parse_merge(self),

      // DCL
      KeywordGrant => D::parse_grant(self),
      KeywordRevoke => D::parse_revoke(self),

      // Transactions
      KeywordBegin => D::parse_begin(self),
      KeywordCommit => D::parse_commit(self),
      KeywordRollback => D::parse_rollback(self),

      // Queries & expressions
      KeywordSelect | KeywordWith | KeywordValues | KeywordFrom | LParen => {
        self.parse_query_statement();
      }

      // Fallback: expression / command
      _ => self.parse_expression_or_command_statement(),
    }
  }

  #[inline]
  fn parse_query_statement(&mut self) {
    D::parse_select(self);
    // TODO: parse_set_operations, parse_pipe_syntax_query, parse_query_modifiers
  }

  #[inline]
  fn parse_expression_or_command_statement(&mut self) {
    todo!("parse_expression_or_command_statement")
  }
}
