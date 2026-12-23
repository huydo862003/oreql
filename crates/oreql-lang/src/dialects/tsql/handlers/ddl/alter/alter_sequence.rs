use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::TsqlDialect;

/// [Dispatch handler] Parse T-SQL `ALTER SEQUENCE seq RESTART [WITH expr]`
#[inline]
pub fn parse_tsql_alter_sequence_restart(context: &mut ParserContext<'_>) {
  context.eat_next_significant_token::<TsqlDialect>(); // RESTART
  if context.eat_if::<TsqlDialect>(OreqlSyntaxKind::KeywordWith) {
    TsqlDialect::parse_expression(context);
  }
}
