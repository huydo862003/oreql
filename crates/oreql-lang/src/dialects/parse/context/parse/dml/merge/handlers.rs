//! Dispatch-table handlers for `MERGE ... WHEN ... THEN` actions (`UPDATE`, `INSERT`).

use crate::dialects::parse::DialectParser;
use crate::dialects::parse::context::ParserContext;
use crate::{OreqlDiagnosticKind, OreqlSyntaxKind};

impl ParserContext<'_> {
  /// [Dispatch handler] Parse `UPDATE SET ...` (wired via `merge_when_actions`)
  #[inline]
  pub fn parse_merge_update_action<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordUpdate));
    self.eat_next_significant_token::<D>(); // UPDATE
    if self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordSet) {
      D::parse_set_clause(self);
    } else {
      let peek = self.peek_next_significant_token::<D>();
      let start = peek.string.start_byte_offset;
      let end = peek.string.end_byte_offset;
      self.emit_error(
        OreqlDiagnosticKind::ExpectedToken { expected: "SET" },
        start,
        end,
      );
    }
  }

  /// [Dispatch handler] Parse `INSERT [(cols)] VALUES (...) | DEFAULT VALUES` (wired via `merge_when_actions`)
  #[inline]
  pub fn parse_merge_insert_action<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordInsert));
    self.eat_next_significant_token::<D>(); // INSERT
    if self.is_at_significant_kind::<D>(OreqlSyntaxKind::LParen) {
      self.parse_parenthesized_column_reference_list::<D>();
    }
    if matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::KeywordValues | OreqlSyntaxKind::KeywordDefault
    ) {
      D::parse_values_clause(self);
    }
  }
}
