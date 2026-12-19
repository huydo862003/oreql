mod handlers;

use crate::base_dialect::DialectParser;
use crate::base_dialect::context::ParserContext;
use crate::types::SyntaxDispatchTable;
use crate::{OreqlDiagnosticKind, OreqlSyntaxKind};

#[derive(Clone, Copy)]
pub struct MergeConfig<'a> {
  pub modifiers: &'a SyntaxDispatchTable,
  pub into_modifiers: &'a SyntaxDispatchTable,
  pub when_actions: &'a SyntaxDispatchTable,
  pub post_when_clauses: &'a SyntaxDispatchTable,
}

impl MergeConfig<'static> {
  /// Construct a `MergeConfig` from a dialect's parser config
  #[inline]
  pub fn from_dialect<D: DialectParser>() -> Self {
    let config = D::parser_config();
    Self {
      modifiers: &config.merge_modifiers,
      into_modifiers: &config.merge_into_modifiers,
      when_actions: &config.merge_when_actions,
      post_when_clauses: &config.merge_post_when_clauses,
    }
  }
}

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
    self.parse_repeatable_dispatch::<D>(config.modifiers);
    self.eat_if::<D>(OreqlSyntaxKind::KeywordInto);
    self.parse_repeatable_dispatch::<D>(config.into_modifiers);

    // Target table expression
    self.parse_table_target::<D>();

    // Recover any redundant tokens before USING
    if !self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordUsing)
      && !D::parser_config()
        .statement_end_tokens
        .contains(self.next_significant_kind::<D>())
    {
      self.synchronize_until::<D>(
        OreqlDiagnosticKind::UnexpectedToken,
        |kind| kind == OreqlSyntaxKind::KeywordUsing,
      );
    }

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
    self.synchronize_statement_trailing_tokens::<D>();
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
          OreqlDiagnosticKind::ExpectedOneOf {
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
        OreqlDiagnosticKind::ExpectedOneOf {
          expected: "UPDATE, DELETE, INSERT, or DO NOTHING",
        },
        start,
        end,
      );
    }

    self.builder.finish_node(OreqlSyntaxKind::MergeWhenClause);
  }
}
