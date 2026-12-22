use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::HiveDialect;

/* Backbone hook implementations */

/// [Backbone hook] Parse `LATERAL VIEW [OUTER] expr alias AS col [, col]`
/// (called from `HiveDialect::parse_from_clause`)
pub fn parse_lateral_view_clause(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordLateralView));
  context.builder.start_node();
  context.eat_next_significant_token::<HiveDialect>(); // LATERAL VIEW
  context.eat_if::<HiveDialect>(OreqlSyntaxKind::KeywordOuter);
  HiveDialect::parse_expression(context); // table-generating function call
  HiveDialect::parse_identifier(context); // virtual table alias
  if context.eat_if::<HiveDialect>(OreqlSyntaxKind::KeywordAs) {
    HiveDialect::parse_identifier(context);
    while context.eat_if::<HiveDialect>(OreqlSyntaxKind::Comma) {
      HiveDialect::parse_identifier(context);
    }
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::LateralViewClause);
}
