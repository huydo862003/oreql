use crate::OreqlSyntaxKind;
use crate::base_dialect::{ObjectHandlerConfig, ObjectTargetKind, ParserContext};
use crate::dialects::DuckdbDialect;

/// [Dispatch handler] Parse DuckDB `DROP MACRO name` (node started by base `parse_drop`)
#[inline]
pub fn parse_duckdb_drop_macro(context: &mut ParserContext<'_>) {
  context.parse_drop_object::<DuckdbDialect>(&ObjectHandlerConfig {
    prefix: &[OreqlSyntaxKind::KeywordMacro],
    node_kind: OreqlSyntaxKind::DropMacroStatement,
    target_kind: ObjectTargetKind::Table,
  });
}

/// [Dispatch handler] Parse DuckDB `DROP MACRO TABLE name` (node started by base `parse_drop`)
#[inline]
pub fn parse_duckdb_drop_macro_table(context: &mut ParserContext<'_>) {
  context.parse_drop_object::<DuckdbDialect>(&ObjectHandlerConfig {
    prefix: &[OreqlSyntaxKind::KeywordMacro, OreqlSyntaxKind::KeywordTable],
    node_kind: OreqlSyntaxKind::DropMacroStatement,
    target_kind: ObjectTargetKind::Table,
  });
}
