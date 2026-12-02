mod handlers;
#[cfg(test)]
mod tests;

use crate::dialects::parse::DialectParser;
use crate::dialects::parse::configs::MergeConfig;
use crate::dialects::parse::context::ParserContext;
use crate::{OreqlDiagnosticKind, OreqlSyntaxKind};

impl ParserContext<'_> {
  /// [Backbone] Parse `MERGE [INTO] target USING source ON cond WHEN [NOT] MATCHED ... [RETURNING ...]`
  #[inline]
  pub fn parse_merge<D: DialectParser>(&mut self, config: &MergeConfig) {
    let checkpoint = self.builder.checkpoint();
    self.parse_merge_body_at::<D>(checkpoint, config);
  }

  /// Parse the `MERGE ...` body starting at `checkpoint` (supporting leading `WITH` CTEs)
  #[inline]
  pub(super) fn parse_merge_body_at<D: DialectParser>(
    &mut self,
    checkpoint: usize,
    config: &MergeConfig,
  ) {
    self.builder.start_node_at(checkpoint);
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordMerge));
    self.eat_next_significant_token::<D>(); // MERGE
    self.eat_if::<D>(OreqlSyntaxKind::KeywordInto);

    // Target table expression
    D::parse_table_expression(self);

    // Source table expression: `USING source [AS alias]`
    self.expect::<D>(
      OreqlSyntaxKind::KeywordUsing,
      OreqlDiagnosticKind::ExpectedToken { expected: "USING" },
    );
    D::parse_table_expression(self);

    // Join condition: `ON condition`
    if self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordOn) {
      self.builder.start_node();
      self.eat_next_significant_token::<D>(); // ON
      D::parse_expression(self);
      self.builder.finish_node(OreqlSyntaxKind::JoinOnClause);
    } else {
      let peek = self.peek_next_significant_token::<D>();
      let start = peek.string.start_byte_offset;
      let end = peek.string.end_byte_offset;
      self.emit_error(
        OreqlDiagnosticKind::ExpectedToken { expected: "ON" },
        start,
        end,
      );
    }

    // One or more `WHEN [NOT] MATCHED ...` branches
    while self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordWhen) {
      self.parse_merge_when_clause::<D>(config);
    }

    // Post-WHEN clauses: RETURNING
    self.parse_unique_dispatch::<D>(config.post_when_clauses);
    self.builder.finish_node(OreqlSyntaxKind::MergeStatement);
  }

  /// Parse `WHEN [NOT] MATCHED [BY TARGET|SOURCE] [AND cond] THEN <action>`
  #[inline]
  fn parse_merge_when_clause<D: DialectParser>(&mut self, config: &MergeConfig) {
    self.builder.start_node();
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordWhen));
    self.eat_next_significant_token::<D>(); // WHEN
    self.eat_if::<D>(OreqlSyntaxKind::KeywordNot);
    self.expect::<D>(
      OreqlSyntaxKind::KeywordMatched,
      OreqlDiagnosticKind::ExpectedToken {
        expected: "MATCHED",
      },
    );

    // Optional `BY TARGET` or `BY SOURCE`
    if self.eat_if::<D>(OreqlSyntaxKind::KeywordBy) {
      if matches!(
        self.next_significant_kind::<D>(),
        OreqlSyntaxKind::KeywordTarget | OreqlSyntaxKind::KeywordSource
      ) {
        self.eat_next_significant_token::<D>();
      } else {
        let peek = self.peek_next_significant_token::<D>();
        let start = peek.string.start_byte_offset;
        let end = peek.string.end_byte_offset;
        self.emit_error(
          OreqlDiagnosticKind::ExpectedToken {
            expected: "TARGET or SOURCE",
          },
          start,
          end,
        );
      }
    }

    // Optional extra condition: `AND expr`
    if self.eat_if::<D>(OreqlSyntaxKind::KeywordAnd) {
      D::parse_expression(self);
    }

    self.expect::<D>(
      OreqlSyntaxKind::KeywordThen,
      OreqlDiagnosticKind::ExpectedToken { expected: "THEN" },
    );

    // Merge action dispatched via `merge_when_actions` (UPDATE / DELETE / INSERT / DO NOTHING)
    if let Some((entry, matched_count)) = config.when_actions.match_prefix::<D>(self) {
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
          expected: "UPDATE, DELETE, INSERT, or DO NOTHING",
        },
        start,
        end,
      );
    }

    self.builder.finish_node(OreqlSyntaxKind::MergeWhenClause);
  }
}
