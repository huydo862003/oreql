mod delete;
mod insert;
mod merge;
mod select;
mod update;

use crate::OreqlSyntaxKind::*;
use crate::dialects::parse::DialectParser;
use crate::dialects::parse::context::ParserContext;

impl ParserContext<'_> {
  /// Parse a query/DML statement (`SELECT`, `WITH`, `VALUES`, `FROM`, `(...)`)
  #[inline]
  pub fn parse_dml_query_statement<D: DialectParser>(&mut self) {
    let kind = self.peek_next_significant_token::<D>().kind;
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
