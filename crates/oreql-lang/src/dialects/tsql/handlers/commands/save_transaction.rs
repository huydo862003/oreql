use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::TsqlDialect;

/// [Dispatch handler] Parse T-SQL `SAVE TRAN[SACTION] savepoint_name`
/// (wired via statement dispatch table)
#[inline]
pub fn parse_tsql_save_transaction_statement(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<TsqlDialect>(); // SAVE
  if !context.eat_if::<TsqlDialect>(OreqlSyntaxKind::KeywordTransaction) {
    TsqlDialect::parse_identifier(context); // TRAN
  }
  TsqlDialect::parse_identifier(context);
  context
    .builder
    .finish_node(OreqlSyntaxKind::SavepointStatement);
}
