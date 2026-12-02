mod handlers;
#[cfg(test)]
mod tests;

use crate::dialects::parse::DialectParser;
use crate::dialects::parse::configs::InsertConfig;
use crate::dialects::parse::context::ParserContext;
use crate::{OreqlDiagnosticKind, OreqlSyntaxKind};

impl ParserContext<'_> {
  /// [Backbone] Parse `INSERT [modifiers] [INTO] target [(cols)] { VALUES ... | DEFAULT VALUES | SET ... | query } [ON CONFLICT ... | ON DUPLICATE KEY ...] [RETURNING ...]`
  #[inline]
  pub fn parse_insert<D: DialectParser>(&mut self, config: &InsertConfig) {
    let checkpoint = self.builder.checkpoint();
    self.parse_insert_body_at::<D>(checkpoint, config);
  }

  /// Parse the `INSERT ...` (or `REPLACE INTO ...`) body starting at `checkpoint` (supporting leading `WITH` CTEs)
  #[inline]
  pub(super) fn parse_insert_body_at<D: DialectParser>(
    &mut self,
    checkpoint: usize,
    config: &InsertConfig,
  ) {
    self.builder.start_node_at(checkpoint);
    debug_assert!(matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::KeywordInsert | OreqlSyntaxKind::KeywordReplace
    ));
    self.eat_next_significant_token::<D>(); // INSERT / REPLACE
    self.parse_repeatable_dispatch::<D>(config.modifiers);

    // Target table and optional column list
    self.builder.start_node();
    self.eat_if::<D>(OreqlSyntaxKind::KeywordInto);
    D::parse_table_expression(self);
    // Distinguish column list `(a, b)` from parenthesized query `(SELECT ...)`
    if self.is_at_significant_kind::<D>(OreqlSyntaxKind::LParen) {
      let after_paren = self.get_token_index_of_nth_significant::<D>(1);
      let inner_kind = self.peek_nth_token::<D>(after_paren).kind;
      if !matches!(
        inner_kind,
        OreqlSyntaxKind::KeywordSelect | OreqlSyntaxKind::KeywordWith
      ) {
        self.parse_parenthesized_column_reference_list::<D>();
      }
    }
    self.builder.finish_node(OreqlSyntaxKind::IntoClause);

    // Optional pre-body clauses (`OVERRIDING SYSTEM|USER VALUE`, SQL Server `OUTPUT ...`)
    self.parse_unique_dispatch::<D>(config.pre_body_clauses);

    // Source body dispatched via `insert_body_clauses` (VALUES / DEFAULT VALUES / SET / query / subquery)
    if let Some((entry, matched_count)) = config.body_clauses.match_prefix::<D>(self) {
      if let Some(parse_fn) = entry.parse_fn {
        parse_fn(self);
      } else {
        for _ in 0..matched_count {
          self.eat_next_significant_token::<D>();
        }
      }
    } else {
      let peek = self.peek_next_significant_token::<D>();
      let start = peek.string.start_byte_offset;
      let end = peek.string.end_byte_offset;
      self.emit_error(
        OreqlDiagnosticKind::ExpectedToken {
          expected: "VALUES, SELECT, or SET",
        },
        start,
        end,
      );
    }

    // Post-body clauses: ON CONFLICT, ON DUPLICATE KEY UPDATE, RETURNING
    self.parse_unique_dispatch::<D>(config.post_body_clauses);
    self.builder.finish_node(OreqlSyntaxKind::InsertStatement);
  }
}
