mod delete;
mod insert;
mod merge;
mod select;
mod update;

use crate::OreqlSyntaxKind::*;
use crate::dialects::parse::DialectParser;
use crate::dialects::parse::context::ParserContext;

impl<D: DialectParser> ParserContext<'_, D> {
  /// Parse a query/DML statement (`SELECT`, `WITH`, `VALUES`, `FROM`, `(...)`)
  #[inline]
  pub fn parse_dml_query_statement(&mut self) {
    let kind = D::peek_next_significant_token(self).kind;
    debug_assert!(
      matches!(
        kind,
        KeywordSelect | KeywordWith | KeywordValues | KeywordFrom | LParen
      ),
      "parse_dml_query_statement called on unexpected token: {kind:?}"
    );
    match kind {
      KeywordSelect => D::parse_select(self),
      _ => {
        D::parse_select(self);
        // TODO: parse_set_operations, parse_pipe_syntax_query, parse_query_modifiers
      }
    }
  }
}
