use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::OracleDialect;

/// [Dispatch handler] Parse Oracle `ALTER SESSION SET param = value ...`
#[inline]
pub fn parse_oracle_alter_session(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<OracleDialect>(OreqlSyntaxKind::KeywordSession));
  context.eat_next_significant_token::<OracleDialect>(); // SESSION
  if context.eat_if::<OracleDialect>(OreqlSyntaxKind::KeywordSet) {
    loop {
      OracleDialect::parse_identifier(context);
      context.expect::<OracleDialect>(
        OreqlSyntaxKind::Eq,
        crate::OreqlDiagnosticKind::ExpectedToken { expected: "=" },
      );
      OracleDialect::parse_expression(context);
      if !matches!(
        context.next_significant_kind::<OracleDialect>(),
        OreqlSyntaxKind::Identifier
      ) {
        break;
      }
    }
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::AlterSessionStatement);
}
