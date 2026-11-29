use crate::OreqlSyntaxKind;

/// A modifier that can appear in a statement, e.g `GLOBAL`, `TEMPORARY`, `IF NOT EXISTS`
#[derive(Debug, Clone, Copy)]
pub struct StatementModifier<'a> {
  pub sequence: &'a [OreqlSyntaxKind],
  pub rank: u8,
  pub conflict_group: Option<u8>,
}
