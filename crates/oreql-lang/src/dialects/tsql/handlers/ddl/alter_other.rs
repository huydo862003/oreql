use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::TsqlDialect;

use super::parse_tsql_object_clauses;

/// Parse T-SQL `ALTER <object> ...` tail (note: `parse_alter` already called `start_node` and ate `ALTER`)
#[inline]
pub fn parse_tsql_alter_object_tail(context: &mut ParserContext<'_>) {
  parse_tsql_object_clauses(context);
  context
    .builder
    .finish_node(OreqlSyntaxKind::AlterObjectStatement);
}

/// Parse T-SQL `ALTER DATABASE name SET ...` (note: `parse_alter` already called `start_node` and ate `ALTER`)
#[inline]
pub fn parse_tsql_alter_database_tail(context: &mut ParserContext<'_>) {
  context.eat_next_significant_token::<TsqlDialect>(); // DATABASE
  TsqlDialect::parse_identifier(context);
  parse_tsql_object_clauses(context);
  context
    .builder
    .finish_node(OreqlSyntaxKind::AlterDatabaseStatement);
}

/// Parse T-SQL `ALTER INDEX name ON table REBUILD|REORGANIZE|DISABLE [WITH (...)]`
#[inline]
pub fn parse_tsql_alter_index(context: &mut ParserContext<'_>) {
  context.eat_next_significant_token::<TsqlDialect>(); // INDEX
  TsqlDialect::parse_identifier(context);
  if context.eat_if::<TsqlDialect>(OreqlSyntaxKind::KeywordOn) {
    TsqlDialect::parse_table_reference(context);
  }
  if matches!(
    context.next_significant_kind::<TsqlDialect>(),
    OreqlSyntaxKind::KeywordRebuild | OreqlSyntaxKind::KeywordDisable | OreqlSyntaxKind::Identifier
  ) {
    context.eat_next_significant_token::<TsqlDialect>();
  }
  if context.eat_if::<TsqlDialect>(OreqlSyntaxKind::KeywordWith) {
    context.parse_parenthesized_expression_list::<TsqlDialect>();
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::AlterIndexStatement);
}

/// Parse T-SQL `ALTER SCHEMA s TRANSFER [class::]entity`
#[inline]
pub fn parse_tsql_alter_schema_transfer(context: &mut ParserContext<'_>) {
  context.eat_next_significant_token::<TsqlDialect>(); // TRANSFER
  TsqlDialect::parse_table_reference(context);
  if context.eat_if::<TsqlDialect>(OreqlSyntaxKind::DColon) {
    TsqlDialect::parse_table_reference(context);
  }
}

/// Parse T-SQL `ALTER SEQUENCE seq RESTART [WITH expr]`
#[inline]
pub fn parse_tsql_alter_sequence_restart(context: &mut ParserContext<'_>) {
  context.eat_next_significant_token::<TsqlDialect>(); // RESTART
  if context.eat_if::<TsqlDialect>(OreqlSyntaxKind::KeywordWith) {
    TsqlDialect::parse_expression(context);
  }
}

/// Parse T-SQL `ALTER VIEW v AS select_stmt`
#[inline]
pub fn parse_tsql_alter_view_as(context: &mut ParserContext<'_>) {
  context.eat_next_significant_token::<TsqlDialect>(); // AS
  TsqlDialect::parse_dml_query_statement(context);
}
