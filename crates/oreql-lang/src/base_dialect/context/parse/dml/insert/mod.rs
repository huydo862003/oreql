mod handlers;

use crate::base_dialect::DialectParser;
use crate::base_dialect::context::ParserContext;
use crate::types::SyntaxDispatchTable;
use crate::{OreqlDiagnosticKind, OreqlSyntaxKind};

#[derive(Clone, Copy)]
pub struct InsertConfig<'a> {
  pub modifiers: &'a SyntaxDispatchTable,
  pub pre_body_clauses: &'a SyntaxDispatchTable,
  pub body_clauses: &'a SyntaxDispatchTable,
  pub post_body_clauses: &'a SyntaxDispatchTable,
}

impl InsertConfig<'static> {
  /// Construct an `InsertConfig` from a dialect's parser config
  #[inline]
  pub fn from_dialect<D: DialectParser>() -> Self {
    let config = D::parser_config();
    Self {
      modifiers: &config.insert_modifiers,
      pre_body_clauses: &config.insert_pre_body_clauses,
      body_clauses: &config.insert_body_clauses,
      post_body_clauses: &config.insert_post_body_clauses,
    }
  }
}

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
    if !self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordInto)
      && self.peek_nth_significant_token::<D>(1).kind == OreqlSyntaxKind::KeywordInto
    {
      self.synchronize_until::<D>(
        OreqlDiagnosticKind::UnexpectedToken,
        |kind| kind == OreqlSyntaxKind::KeywordInto,
      );
    }
    self.eat_if::<D>(OreqlSyntaxKind::KeywordInto);
    self.parse_table_target::<D>();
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
        OreqlDiagnosticKind::ExpectedOneOf {
          expected: "VALUES, SELECT, or SET",
        },
        start,
        end,
      );
    }

    // Post-body clauses: ON CONFLICT, ON DUPLICATE KEY UPDATE, RETURNING
    self.parse_unique_dispatch::<D>(config.post_body_clauses);
    self.synchronize_statement_trailing_tokens::<D>();
    self.builder.finish_node(OreqlSyntaxKind::InsertStatement);
  }
}
