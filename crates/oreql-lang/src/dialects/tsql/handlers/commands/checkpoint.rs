use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::TsqlDialect;

/// [Dispatch handler] Parse T-SQL `CHECKPOINT [checkpoint_duration]`
/// (wired via statement dispatch table)
#[inline]
pub fn parse_tsql_checkpoint_statement(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<TsqlDialect>(); // CHECKPOINT
  if !context.is_at_statement_end::<TsqlDialect>() {
    TsqlDialect::parse_expression(context);
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::CheckpointStatement);
}
