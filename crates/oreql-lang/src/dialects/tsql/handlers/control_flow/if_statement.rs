use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::TsqlDialect;

/// [Dispatch handler] Parse T-SQL `IF cond stmt [ELSE stmt]`
/// (wired via statement dispatch table)
#[inline]
pub fn parse_tsql_if_statement(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<TsqlDialect>(); // IF
  TsqlDialect::parse_expression(context);
  TsqlDialect::parse_statement(context);
  if context.eat_if::<TsqlDialect>(OreqlSyntaxKind::KeywordElse) {
    TsqlDialect::parse_statement(context);
  }
  context.builder.finish_node(OreqlSyntaxKind::IfStatement);
}
