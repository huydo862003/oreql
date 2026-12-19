use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::TsqlDialect;

use crate::dialects::tsql::handlers::ddl::parse_tsql_object_clauses;

/// Shared helper for T-SQL `ENABLE|DISABLE TRIGGER ... ON ...`
#[inline]
fn parse_tsql_enable_or_disable(context: &mut ParserContext<'_>, node_kind: OreqlSyntaxKind) {
  context.builder.start_node();
  context.eat_next_significant_token::<TsqlDialect>(); // ENABLE | DISABLE
  context.expect::<TsqlDialect>(
    OreqlSyntaxKind::KeywordTrigger,
    crate::OreqlDiagnosticKind::ExpectedToken {
      expected: "TRIGGER",
    },
  );
  if !context.eat_if::<TsqlDialect>(OreqlSyntaxKind::KeywordAll) {
    TsqlDialect::parse_table_reference(context);
    while context.eat_if::<TsqlDialect>(OreqlSyntaxKind::Comma) {
      TsqlDialect::parse_table_reference(context);
    }
  }
  context.expect::<TsqlDialect>(
    OreqlSyntaxKind::KeywordOn,
    crate::OreqlDiagnosticKind::ExpectedToken { expected: "ON" },
  );
  if context.eat_if::<TsqlDialect>(OreqlSyntaxKind::KeywordAll) {
    TsqlDialect::parse_identifier(context); // SERVER
  } else if !context.eat_if::<TsqlDialect>(OreqlSyntaxKind::KeywordDatabase) {
    TsqlDialect::parse_table_reference(context);
  }
  context.builder.finish_node(node_kind);
}

/// Parse T-SQL `ENABLE TRIGGER ... ON ...`
#[inline]
pub fn parse_tsql_enable_statement(context: &mut ParserContext<'_>) {
  parse_tsql_enable_or_disable(
    context,
    OreqlSyntaxKind::EnableStatement,
  );
}

/// Parse T-SQL `DISABLE TRIGGER ... ON ...`
#[inline]
pub fn parse_tsql_disable_statement(context: &mut ParserContext<'_>) {
  parse_tsql_enable_or_disable(
    context,
    OreqlSyntaxKind::DisableStatement,
  );
}

/// Parse T-SQL `OPEN { cursor_name | MASTER KEY ... | SYMMETRIC KEY name ... }`
#[inline]
pub fn parse_tsql_open_statement(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<TsqlDialect>(); // OPEN
  parse_tsql_object_clauses(context);
  context.builder.finish_node(OreqlSyntaxKind::OpenStatement);
}

/// Parse T-SQL `DENY privileges [ON target] TO grantees [CASCADE] [AS principal]`
#[inline]
pub fn parse_tsql_deny_statement(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<TsqlDialect>(); // DENY
  context.parse_privilege_or_role_list::<TsqlDialect>();
  if context.is_at_significant_kind::<TsqlDialect>(OreqlSyntaxKind::KeywordOn) {
    context.builder.start_node();
    context.eat_next_significant_token::<TsqlDialect>(); // ON
    TsqlDialect::parse_grant_target(context);
    context
      .builder
      .finish_node(OreqlSyntaxKind::GrantTargetClause);
  }
  if context.expect::<TsqlDialect>(
    OreqlSyntaxKind::KeywordTo,
    crate::OreqlDiagnosticKind::ExpectedToken { expected: "TO" },
  ) {
    context.parse_grant_grantees::<TsqlDialect>();
  }
  context.eat_if::<TsqlDialect>(OreqlSyntaxKind::KeywordCascade);
  if context.eat_if::<TsqlDialect>(OreqlSyntaxKind::KeywordAs) {
    TsqlDialect::parse_identifier(context);
  }
  context.builder.finish_node(OreqlSyntaxKind::DenyStatement);
}
