use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::PostgresDialect;

/// Parse `CREATE POLICY name ON table [AS ...] [FOR ...] [TO ...] [USING (...)] [WITH CHECK (...)]`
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
  PostgresDialect::parse_table_reference(context);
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

/// Parse `CREATE [OR REPLACE] RULE name AS ON event TO table [WHERE cond] DO [ALSO|INSTEAD] {NOTHING | cmd}`
pub fn parse_create_rule_statement(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<PostgresDialect>(); // CREATE
  if context.eat_if::<PostgresDialect>(OreqlSyntaxKind::KeywordOr) {
    context.expect::<PostgresDialect>(
      OreqlSyntaxKind::KeywordReplace,
      crate::OreqlDiagnosticKind::ExpectedToken {
        expected: "REPLACE",
      },
    );
  }
  context.expect::<PostgresDialect>(
    OreqlSyntaxKind::KeywordRule,
    crate::OreqlDiagnosticKind::ExpectedToken { expected: "RULE" },
  );
  PostgresDialect::parse_identifier(context);
  context.expect::<PostgresDialect>(
    OreqlSyntaxKind::KeywordAs,
    crate::OreqlDiagnosticKind::ExpectedToken { expected: "AS" },
  );
  context.expect::<PostgresDialect>(
    OreqlSyntaxKind::KeywordOn,
    crate::OreqlDiagnosticKind::ExpectedToken { expected: "ON" },
  );
  context.eat_next_significant_token::<PostgresDialect>(); // SELECT | INSERT | UPDATE | DELETE
  context.expect::<PostgresDialect>(
    OreqlSyntaxKind::KeywordTo,
    crate::OreqlDiagnosticKind::ExpectedToken { expected: "TO" },
  );
  PostgresDialect::parse_table_reference(context);
  if context.is_at_significant_kind::<PostgresDialect>(OreqlSyntaxKind::KeywordWhere) {
    PostgresDialect::parse_where_clause(context);
  }
  context.expect::<PostgresDialect>(
    OreqlSyntaxKind::KeywordDo,
    crate::OreqlDiagnosticKind::ExpectedToken { expected: "DO" },
  );
  if !context.eat_if::<PostgresDialect>(OreqlSyntaxKind::KeywordInstead)
    && context.is_at_significant_kind::<PostgresDialect>(OreqlSyntaxKind::Identifier)
  {
    context.eat_next_significant_token::<PostgresDialect>(); // ALSO
  }
  if context.is_at_significant_kind::<PostgresDialect>(OreqlSyntaxKind::KeywordNothing) {
    context.eat_next_significant_token::<PostgresDialect>();
  } else if context.eat_if::<PostgresDialect>(OreqlSyntaxKind::LParen) {
    while !matches!(
      context.next_significant_kind::<PostgresDialect>(),
      OreqlSyntaxKind::RParen | OreqlSyntaxKind::Eof
    ) {
      if !context.eat_if::<PostgresDialect>(OreqlSyntaxKind::Semicolon) {
        PostgresDialect::parse_statement(context);
      }
    }
    context.expect::<PostgresDialect>(
      OreqlSyntaxKind::RParen,
      crate::OreqlDiagnosticKind::ExpectedToken { expected: ")" },
    );
  } else {
    PostgresDialect::parse_statement(context);
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::CreateRuleStatement);
}
