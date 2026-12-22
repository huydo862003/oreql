use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::TrinoDialect;

/// [Dispatch handler] Parse Trino `WITH FUNCTION f(params) RETURNS type RETURN body SELECT ...`
///
/// Trino inline function definitions appear in a WITH clause before a SELECT statement.
/// The function is defined with RETURNS + RETURN (not CREATE FUNCTION syntax).
pub fn parse_trino_with_function_statement(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  // Build the WithClause containing the function definition(s)
  context.builder.start_node();
  context.eat_next_significant_token::<TrinoDialect>(); // WITH
  parse_function_definition(context);
  while context.eat_if::<TrinoDialect>(OreqlSyntaxKind::Comma) {
    if context.is_at_significant_kind::<TrinoDialect>(OreqlSyntaxKind::KeywordFunction) {
      parse_function_definition(context);
    }
  }
  context.builder.finish_node(OreqlSyntaxKind::WithClause);
  // Parse the main query that follows (SELECT, INSERT, etc.)
  TrinoDialect::parse_dml_query_statement(context);
  context.builder.finish_node(OreqlSyntaxKind::SelectStatement);
}

fn parse_function_definition(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<TrinoDialect>(); // FUNCTION
  TrinoDialect::parse_name_reference(context); // function name
  // Parameter list: ( [IN|OUT|INOUT] name type, ... )
  if context.is_at_significant_kind::<TrinoDialect>(OreqlSyntaxKind::LParen) {
    context.eat_next_significant_token::<TrinoDialect>(); // (
    context.parse_create_routine_params::<TrinoDialect>();
    context.expect::<TrinoDialect>(
      OreqlSyntaxKind::RParen,
      crate::OreqlDiagnosticKind::ExpectedToken { expected: ")" },
    );
  }
  // RETURNS type
  if context.eat_if::<TrinoDialect>(OreqlSyntaxKind::KeywordReturns) {
    TrinoDialect::parse_data_type(context);
  }
  // RETURN body_expression
  if context.eat_if::<TrinoDialect>(OreqlSyntaxKind::KeywordReturn) {
    TrinoDialect::parse_expression(context);
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::WithFunctionDefinition);
}
