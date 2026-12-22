use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::PostgresDialect;

/* Dispatch handlers */

/// [Dispatch handler] Parse `ALTER DEFAULT PRIVILEGES [FOR ROLE/USER ...] [IN SCHEMA ...] {GRANT | REVOKE}`
/// (wired via `alter_post_keyword_clauses`)
pub fn parse_alter_default_privileges_statement(context: &mut ParserContext<'_>) {
  // `parse_alter` already called `start_node()` and consumed `ALTER`
  context.expect::<PostgresDialect>(
    OreqlSyntaxKind::KeywordDefault,
    crate::OreqlDiagnosticKind::ExpectedToken {
      expected: "DEFAULT",
    },
  );
  context.expect::<PostgresDialect>(
    OreqlSyntaxKind::KeywordPrivileges,
    crate::OreqlDiagnosticKind::ExpectedToken {
      expected: "PRIVILEGES",
    },
  );
  while matches!(
    context.next_significant_kind::<PostgresDialect>(),
    OreqlSyntaxKind::KeywordFor | OreqlSyntaxKind::KeywordIn
  ) {
    if context.eat_if::<PostgresDialect>(OreqlSyntaxKind::KeywordFor) {
      context.eat_next_significant_token::<PostgresDialect>(); // ROLE | USER
      PostgresDialect::parse_identifier(context);
      while context.eat_if::<PostgresDialect>(OreqlSyntaxKind::Comma) {
        PostgresDialect::parse_identifier(context);
      }
    } else if context.eat_if::<PostgresDialect>(OreqlSyntaxKind::KeywordIn) {
      context.expect::<PostgresDialect>(
        OreqlSyntaxKind::KeywordSchema,
        crate::OreqlDiagnosticKind::ExpectedToken { expected: "SCHEMA" },
      );
      PostgresDialect::parse_identifier(context);
      while context.eat_if::<PostgresDialect>(OreqlSyntaxKind::Comma) {
        PostgresDialect::parse_identifier(context);
      }
    }
  }
  match context.next_significant_kind::<PostgresDialect>() {
    OreqlSyntaxKind::KeywordGrant => PostgresDialect::parse_grant(context),
    OreqlSyntaxKind::KeywordRevoke => PostgresDialect::parse_revoke(context),
    _ => {}
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::AlterDefaultPrivilegesStatement);
}
