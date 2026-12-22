use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::TsqlDialect;

/// [Dispatch handler] Parse T-SQL `EXEC[UTE] [@ret =] proc_name [args...]` statement
/// (wired via statement dispatch table)
#[inline]
pub fn parse_tsql_exec_statement(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<TsqlDialect>(); // EXEC | EXECUTE
  if context.is_at_significant_kind::<TsqlDialect>(OreqlSyntaxKind::LParen) {
    context.parse_parenthesized_expression_list::<TsqlDialect>();
  } else {
    TsqlDialect::parse_expression(context);
    if !context.is_at_statement_end::<TsqlDialect>()
      && TsqlDialect::parser_config()
        .statements
        .match_prefix::<TsqlDialect>(context)
        .is_none()
    {
      TsqlDialect::parse_expression(context);
      while context.eat_if::<TsqlDialect>(OreqlSyntaxKind::Comma) {
        TsqlDialect::parse_expression(context);
      }
    }
  }
  context.builder.finish_node(OreqlSyntaxKind::ExecStatement);
}
