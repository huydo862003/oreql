mod clauses;
mod dcl;
mod ddl;
pub use ddl::{
  CreateTableConfig, CreateTableConflictGroupsConfig, CreateTablePostAliasConfig,
  CreateTablePostBodyConfig, CreateTablePostNameConfig, CreateTablePostSchemaConfig,
  CreateTablePostfixModifierConfig, CreateTablePrefixModifierConfig, CreateTableSchemaConfig,
};
mod dml;
mod expressions;
mod statements;
mod transactions;

use crate::dialects::parse::DialectParser;
use crate::types::SyntaxDispatchTable;

use super::ParserContext;

impl ParserContext<'_> {
  /// Parse ranked dispatch table entries, pushing matched tokens into the current node
  pub fn parse_with_dispatch_table<D: DialectParser, G: Copy + Into<u8>>(
    &mut self,
    table: &SyntaxDispatchTable<G>,
  ) {
    let mut last_rank = 0u8;

    while let Some((entry, matched_count)) = table
      .match_prefix::<D>(self)
      .filter(|(entry, _)| entry.rank >= last_rank)
    {
      last_rank = entry.rank;
      if let Some(parse_fn) = entry.parse_fn {
        parse_fn(self);
      } else {
        for _ in 0..matched_count {
          D::eat_next_significant_token(self);
        }
      }
    }
  }
}
