use crate::OreqlSyntaxKind;
use crate::base_dialect::{ObjectHandlerConfig, ObjectTargetKind, ParserContext};
use crate::dialects::OracleDialect;

/// [Dispatch handler] Parse Oracle `DROP SYNONYM [IF EXISTS] name` (node started by base `parse_drop`)
#[inline]
pub fn parse_oracle_drop_synonym(context: &mut ParserContext<'_>) {
  context.parse_drop_object::<OracleDialect>(&ObjectHandlerConfig {
    prefix: &[OreqlSyntaxKind::KeywordSynonym],
    node_kind: OreqlSyntaxKind::DropSynonymStatement,
    target_kind: ObjectTargetKind::Table,
  });
}

/// [Dispatch handler] Parse Oracle `DROP PUBLIC SYNONYM [IF EXISTS] name` (node started by base `parse_drop`)
#[inline]
pub fn parse_oracle_drop_public_synonym(context: &mut ParserContext<'_>) {
  context.eat_next_significant_token::<OracleDialect>(); // PUBLIC
  context.parse_drop_object::<OracleDialect>(&ObjectHandlerConfig {
    prefix: &[OreqlSyntaxKind::KeywordSynonym],
    node_kind: OreqlSyntaxKind::DropSynonymStatement,
    target_kind: ObjectTargetKind::Table,
  });
}
