use crate::OreqlDiagnosticKind;
use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::DuckdbDialect;

/* Dispatch handlers */

/// [Dispatch handler] Parse `CREATE [OR REPLACE] MACRO name(params) AS [TABLE] expr`
/// (wired via create dispatch table)
pub fn parse_create_macro(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  debug_assert!(context.is_at_significant_kind::<DuckdbDialect>(OreqlSyntaxKind::KeywordCreate));
  context.eat_next_significant_token::<DuckdbDialect>(); // CREATE
  // Optional OR REPLACE
  if context.is_at_significant_kind::<DuckdbDialect>(OreqlSyntaxKind::KeywordOr) {
    context.eat_next_significant_token::<DuckdbDialect>(); // OR
    context.eat_if::<DuckdbDialect>(OreqlSyntaxKind::KeywordReplace);
  }
  context.expect::<DuckdbDialect>(
    OreqlSyntaxKind::KeywordMacro,
    OreqlDiagnosticKind::ExpectedToken { expected: "MACRO" },
  );

  // Name
  DuckdbDialect::parse_name_reference(context);

  // Parameters (a, b := default)
  context.expect::<DuckdbDialect>(
    OreqlSyntaxKind::LParen,
    OreqlDiagnosticKind::ExpectedToken { expected: "(" },
  );
  if !context.is_at_significant_kind::<DuckdbDialect>(OreqlSyntaxKind::RParen) {
    parse_macro_param(context);
    while context.eat_if::<DuckdbDialect>(OreqlSyntaxKind::Comma) {
      parse_macro_param(context);
    }
  }
  context.expect::<DuckdbDialect>(
    OreqlSyntaxKind::RParen,
    OreqlDiagnosticKind::ExpectedToken { expected: ")" },
  );

  // AS [TABLE] body
  context.expect::<DuckdbDialect>(
    OreqlSyntaxKind::KeywordAs,
    OreqlDiagnosticKind::ExpectedToken { expected: "AS" },
  );
  let is_table = context.eat_if::<DuckdbDialect>(OreqlSyntaxKind::KeywordTable);
  if is_table {
    DuckdbDialect::parse_dml_query_statement(context);
  } else {
    DuckdbDialect::parse_expression(context);
  }

  context
    .builder
    .finish_node(OreqlSyntaxKind::CreateMacroStatement);
}

fn parse_macro_param(context: &mut ParserContext<'_>) {
  DuckdbDialect::parse_identifier(context);
  // Optional default: := expr
  if context.eat_if::<DuckdbDialect>(OreqlSyntaxKind::ColonEq) {
    DuckdbDialect::parse_expression(context);
  }
}
