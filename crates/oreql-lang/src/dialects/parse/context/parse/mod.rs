mod clauses;
mod dcl;
mod ddl;
pub use ddl::{
  CreateTableConfig, CreateTablePostAliasConfig, CreateTablePostBodyConfig,
  CreateTablePostNameConfig, CreateTablePostSchemaConfig, CreateTablePostfixModifierConfig,
  CreateTablePrefixModifierConfig, CreateTableSchemaConfig,
};
mod dml;
mod expressions;
mod statements;
mod transactions;

use crate::OreqlDiagnosticKind;
use crate::dialects::parse::DialectParser;
use crate::types::SyntaxDispatchTable;

use super::{ParseStatementState, ParserContext};

impl ParserContext<'_> {
  fn check_and_emit_conflict<D: DialectParser>(&mut self, group: u8) {
    let conflicting = match &mut self.statement_state {
      ParseStatementState::CreateTable { seen_conflicts } => seen_conflicts.test_and_insert(group),
      _ => false,
    };
    if conflicting {
      let start = D::peek_next_significant_token(self)
        .string
        .start_byte_offset;
      let end = D::peek_next_significant_token(self).string.end_byte_offset;
      self.emit_error(OreqlDiagnosticKind::ConflictingModifiers, start, end);
    }
  }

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
      if let Some(group) = entry.conflict_group {
        self.check_and_emit_conflict::<D>(group.into());
      }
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
