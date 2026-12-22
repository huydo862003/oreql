use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::TsqlDialect;

/// [Dispatch handler] Parse T-SQL `DENY privileges [ON target] TO grantees [CASCADE] [AS principal]`
/// (wired via statement dispatch table)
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
