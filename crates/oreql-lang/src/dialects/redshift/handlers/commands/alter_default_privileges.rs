use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::RedshiftDialect;

/* Dispatch handlers */

/// [Dispatch handler] Parse `ALTER DEFAULT PRIVILEGES [FOR USER/ROLE ...] [IN SCHEMA ...] {GRANT | REVOKE} ...`
/// (wired via alter statement dispatch; cursor at DEFAULT)
pub fn parse_redshift_alter_default_privileges(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<RedshiftDialect>(OreqlSyntaxKind::KeywordDefault));
  context.eat_next_significant_token::<RedshiftDialect>(); // DEFAULT
  context.expect::<RedshiftDialect>(
    OreqlSyntaxKind::KeywordPrivileges,
    crate::OreqlDiagnosticKind::ExpectedToken {
      expected: "PRIVILEGES",
    },
  );
  while matches!(
    context.next_significant_kind::<RedshiftDialect>(),
    OreqlSyntaxKind::KeywordFor | OreqlSyntaxKind::KeywordIn
  ) {
    if context.eat_if::<RedshiftDialect>(OreqlSyntaxKind::KeywordFor) {
      context.eat_next_significant_token::<RedshiftDialect>(); // USER | ROLE
      RedshiftDialect::parse_identifier(context);
      while context.eat_if::<RedshiftDialect>(OreqlSyntaxKind::Comma) {
        RedshiftDialect::parse_identifier(context);
      }
    } else if context.eat_if::<RedshiftDialect>(OreqlSyntaxKind::KeywordIn) {
      context.expect::<RedshiftDialect>(
        OreqlSyntaxKind::KeywordSchema,
        crate::OreqlDiagnosticKind::ExpectedToken { expected: "SCHEMA" },
      );
      RedshiftDialect::parse_identifier(context);
      while context.eat_if::<RedshiftDialect>(OreqlSyntaxKind::Comma) {
        RedshiftDialect::parse_identifier(context);
      }
    }
  }
  match context.next_significant_kind::<RedshiftDialect>() {
    OreqlSyntaxKind::KeywordGrant => RedshiftDialect::parse_grant(context),
    OreqlSyntaxKind::KeywordRevoke => RedshiftDialect::parse_revoke(context),
    _ => {}
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::AlterDefaultPrivilegesStatement);
}
