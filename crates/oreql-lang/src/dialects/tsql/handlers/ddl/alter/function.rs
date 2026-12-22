use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::TsqlDialect;

/// [Dispatch handler] Parse T-SQL `ALTER FUNCTION name (params) RETURNS type [WITH ...] AS BEGIN ... END`
/// T-SQL ALTER FUNCTION is essentially a full re-definition of the function body
#[inline]
pub fn parse_tsql_alter_function(context: &mut ParserContext<'_>) {
  context.eat_next_significant_token::<TsqlDialect>(); // FUNCTION
  TsqlDialect::parse_name_reference(context);
  // Optional parameter list
  if context.is_at_significant_kind::<TsqlDialect>(OreqlSyntaxKind::LParen) {
    context.eat_next_significant_token::<TsqlDialect>(); // (
    context.parse_create_routine_params::<TsqlDialect>();
    context.eat_if::<TsqlDialect>(OreqlSyntaxKind::RParen);
  }
  // Parse RETURNS / WITH / AS BEGIN...END via create_function_properties dispatch
  TsqlDialect::parse_create_function_properties(context);
  context
    .builder
    .finish_node(OreqlSyntaxKind::AlterFunctionStatement);
}

/// [Dispatch handler] Parse T-SQL `ALTER PROCEDURE name (params) [WITH ...] AS BEGIN ... END`
/// T-SQL ALTER PROCEDURE is essentially a full re-definition of the procedure body
#[inline]
pub fn parse_tsql_alter_procedure(context: &mut ParserContext<'_>) {
  context.eat_next_significant_token::<TsqlDialect>(); // PROCEDURE
  TsqlDialect::parse_name_reference(context);
  // Optional parameter list in parens or bare (T-SQL allows both)
  if context.is_at_significant_kind::<TsqlDialect>(OreqlSyntaxKind::LParen) {
    context.eat_next_significant_token::<TsqlDialect>(); // (
    context.parse_create_routine_params::<TsqlDialect>();
    context.eat_if::<TsqlDialect>(OreqlSyntaxKind::RParen);
  } else {
    // Bare parameters (no parens)
    while context.is_at_significant_kind::<TsqlDialect>(OreqlSyntaxKind::Parameter) {
      context.builder.start_node();
      context.eat_next_significant_token::<TsqlDialect>(); // @param
      TsqlDialect::parse_data_type(context);
      // Optional default
      if context.eat_if::<TsqlDialect>(OreqlSyntaxKind::Eq) {
        TsqlDialect::parse_expression(context);
      }
      // Optional OUTPUT
      if !context.eat_if::<TsqlDialect>(OreqlSyntaxKind::KeywordOutput) {
        context.eat_if::<TsqlDialect>(OreqlSyntaxKind::KeywordOut);
      }
      context.builder.finish_node(OreqlSyntaxKind::ColumnDefinition);
      if !context.eat_if::<TsqlDialect>(OreqlSyntaxKind::Comma) {
        break;
      }
    }
  }
  // Parse WITH / AS BEGIN...END via create_procedure_properties dispatch
  TsqlDialect::parse_create_procedure_properties(context);
  context
    .builder
    .finish_node(OreqlSyntaxKind::AlterProcedureStatement);
}
