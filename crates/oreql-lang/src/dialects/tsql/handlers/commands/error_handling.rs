use crate::OreqlSyntaxKind;
use crate::base_dialect::ParserContext;
use crate::dialects::TsqlDialect;

use crate::dialects::tsql::handlers::ddl::parse_tsql_with_clause;
use crate::dialects::tsql::handlers::dml::parse_tsql_expression_list;

/// Parse T-SQL `THROW [error_number, message, state]`
#[inline]
pub fn parse_tsql_throw_statement(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<TsqlDialect>(); // THROW
  if !context.is_at_statement_end::<TsqlDialect>() {
    parse_tsql_expression_list(context);
  }
  context.builder.finish_node(OreqlSyntaxKind::ThrowStatement);
}

/// Parse T-SQL `RAISERROR (msg, severity, state [, arg...]) [WITH option [, ...]]`
#[inline]
pub fn parse_tsql_raiserror_statement(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<TsqlDialect>(); // RAISERROR
  context.parse_parenthesized_expression_list::<TsqlDialect>();
  if context.is_at_significant_kind::<TsqlDialect>(OreqlSyntaxKind::KeywordWith) {
    parse_tsql_with_clause(context);
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::RaiserrorStatement);
}
