use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::PostgresDialect;

/// [Dispatch handler] Parse `CREATE POLICY name ON table [AS ...] [FOR ...] [TO ...] [USING (...)] [WITH CHECK (...)]`
pub fn parse_create_policy_statement(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<PostgresDialect>(); // CREATE
  context.expect::<PostgresDialect>(
    OreqlSyntaxKind::KeywordPolicy,
    crate::OreqlDiagnosticKind::ExpectedToken { expected: "POLICY" },
  );
  PostgresDialect::parse_identifier(context);
  context.expect::<PostgresDialect>(
    OreqlSyntaxKind::KeywordOn,
    crate::OreqlDiagnosticKind::ExpectedToken { expected: "ON" },
  );
  PostgresDialect::parse_name_reference(context);
  if context.eat_if::<PostgresDialect>(OreqlSyntaxKind::KeywordAs) {
    PostgresDialect::parse_identifier(context);
  }
  if context.eat_if::<PostgresDialect>(OreqlSyntaxKind::KeywordFor) {
    context.eat_next_significant_token::<PostgresDialect>(); // ALL | SELECT | INSERT | UPDATE | DELETE
  }
  if context.eat_if::<PostgresDialect>(OreqlSyntaxKind::KeywordTo) {
    PostgresDialect::parse_identifier(context);
    while context.eat_if::<PostgresDialect>(OreqlSyntaxKind::Comma) {
      PostgresDialect::parse_identifier(context);
    }
  }
  if context.eat_if::<PostgresDialect>(OreqlSyntaxKind::KeywordUsing) {
    PostgresDialect::parse_expression(context);
  }
  if context.eat_if::<PostgresDialect>(OreqlSyntaxKind::KeywordWith) {
    context.expect::<PostgresDialect>(
      OreqlSyntaxKind::KeywordCheck,
      crate::OreqlDiagnosticKind::ExpectedToken { expected: "CHECK" },
    );
    PostgresDialect::parse_expression(context);
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::CreatePolicyStatement);
}
