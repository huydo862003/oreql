use crate::OreqlSyntaxKind;
use crate::base_dialect::ParserContext;
use crate::dialects::TsqlDialect;

/// [Dispatch handler] Parse T-SQL `GO [count]` batch separator
/// (wired via statement dispatch table)
#[inline]
pub fn parse_tsql_go_batch_separator(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<TsqlDialect>(); // GO
  if context.is_at_significant_kind::<TsqlDialect>(OreqlSyntaxKind::Number) {
    context.eat_next_significant_token::<TsqlDialect>();
  }
  context.builder.finish_node(OreqlSyntaxKind::BatchSeparator);
}
