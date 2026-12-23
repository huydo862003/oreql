use crate::OreqlSyntaxKind;
use crate::base_dialect::ParserContext;
use crate::dialects::OracleDialect;

/// [Dispatch handler] Parse Oracle `CREATE MATERIALIZED VIEW ... REFRESH [FAST|COMPLETE|FORCE] [ON COMMIT|ON DEMAND]`
#[inline]
pub fn parse_oracle_mview_refresh(context: &mut ParserContext<'_>) {
  context.eat_next_significant_token::<OracleDialect>(); // REFRESH
  if context.is_at_significant_kind::<OracleDialect>(OreqlSyntaxKind::Identifier) {
    context.eat_next_significant_token::<OracleDialect>(); // FAST | COMPLETE | FORCE
  }
  if context.eat_if::<OracleDialect>(OreqlSyntaxKind::KeywordOn)
    && matches!(
      context.next_significant_kind::<OracleDialect>(),
      OreqlSyntaxKind::KeywordCommit | OreqlSyntaxKind::Identifier
    )
  {
    context.eat_next_significant_token::<OracleDialect>(); // COMMIT | DEMAND
  }
}
