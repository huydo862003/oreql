mod commands;
mod ddl;
mod dml;

pub use commands::*;
pub use ddl::*;
pub use dml::*;

use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::HiveDialect;

/// Eat `PARTITION (spec)` - the keyword and optional parenthesised spec.
pub fn parse_partition_spec(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordPartition));
  context.eat_next_significant_token::<HiveDialect>(); // PARTITION
  if context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::LParen) {
    HiveDialect::parse_atom(context);
  }
}
