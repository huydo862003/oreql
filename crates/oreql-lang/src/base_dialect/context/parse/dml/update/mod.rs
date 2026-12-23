use crate::base_dialect::DialectParser;
use crate::base_dialect::context::ParserContext;
use crate::types::SyntaxDispatchTable;
use crate::{OreqlDiagnosticKind, OreqlSyntaxKind};

#[derive(Clone, Copy)]
pub struct UpdateConfig<'a> {
  pub modifiers: &'a SyntaxDispatchTable,
  pub post_table_clauses: &'a SyntaxDispatchTable,
  pub post_set_clauses: &'a SyntaxDispatchTable,
}

impl UpdateConfig<'static> {
  /// Construct an `UpdateConfig` from a dialect's parser config
  #[inline]
  pub fn from_dialect<D: DialectParser>() -> Self {
    let config = D::parser_config();
    Self {
      modifiers: &config.update_modifiers,
      post_table_clauses: &config.update_post_table_clauses,
      post_set_clauses: &config.update_post_set_clauses,
    }
  }
}

impl ParserContext<'_> {
  /// [Backbone] Parse `UPDATE [modifiers] target SET col = expr [, ...] [FROM ...] [WHERE ...] [ORDER BY ...] [LIMIT ...] [RETURNING ...]`
  #[inline]
  pub fn parse_update<D: DialectParser>(&mut self, config: &UpdateConfig) {
    let checkpoint = self.builder.checkpoint();
    self.parse_update_body_at::<D>(checkpoint, config);
  }

  /// Parse the `UPDATE ...` body starting at `checkpoint` (supporting leading `WITH` CTEs)
  #[inline]
  pub(super) fn parse_update_body_at<D: DialectParser>(
    &mut self,
    checkpoint: usize,
    config: &UpdateConfig,
  ) {
    self.builder.start_node_at(checkpoint);
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordUpdate));
    self.eat_next_significant_token::<D>(); // UPDATE
    self.parse_dispatch::<D>(config.modifiers);

    // Target table expression (supports aliases and MySQL multi-table JOINs)
    D::parse_from_tables(self);

    // Post-table clauses before SET, e.g SQLite `INDEXED BY idx`
    self.parse_dispatch::<D>(config.post_table_clauses);

    // Recover any redundant tokens before SET
    if !self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordSet)
      && !D::parser_config()
        .statement_end_tokens
        .contains(self.next_significant_kind::<D>())
    {
      self.synchronize_until::<D>(
        OreqlDiagnosticKind::UnexpectedToken,
        |kind| kind == OreqlSyntaxKind::KeywordSet,
      );
    }

    // Required SET clause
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

    // Post-SET clauses: FROM, WHERE, ORDER BY, LIMIT, RETURNING
    self.parse_dispatch::<D>(config.post_set_clauses);
    self.synchronize_statement_trailing_tokens::<D>();
    self.builder.finish_node(OreqlSyntaxKind::UpdateStatement);
  }
}
