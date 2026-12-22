//! Dispatch-table leaf handlers for `CREATE INDEX` post-body properties

use crate::OreqlSyntaxKind;
use crate::base_dialect::DialectParser;
use crate::base_dialect::context::ParserContext;

impl ParserContext<'_> {
  /// [Dispatch handler] `INCLUDE (col, ...)`
  #[inline]
  pub(crate) fn parse_index_include_columns<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordInclude));
    self.eat_next_significant_token::<D>(); // INCLUDE
    self.parse_parenthesized_identifier_list::<D>();
  }


  /// [Dispatch handler] `USING method`
  #[inline]
  pub(crate) fn parse_index_using_method<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordUsing));
    self.eat_next_significant_token::<D>(); // USING
    D::parse_identifier(self);
  }
}
