use crate::OreqlSyntaxKind;
use crate::base_dialect::DialectParser;
use crate::base_dialect::context::ParserContext;
use crate::types::SyntaxDispatchTable;

#[derive(Clone, Copy)]
pub struct DeleteConfig<'a> {
  pub modifiers: &'a SyntaxDispatchTable,
  pub from_modifiers: &'a SyntaxDispatchTable,
  pub post_from_clauses: &'a SyntaxDispatchTable,
}

impl DeleteConfig<'static> {
  /// Construct a `DeleteConfig` from a dialect's parser config
  #[inline]
  pub fn from_dialect<D: DialectParser>() -> Self {
    let config = D::parser_config();
    Self {
      modifiers: &config.delete_modifiers,
      from_modifiers: &config.delete_from_modifiers,
      post_from_clauses: &config.delete_post_from_clauses,
    }
  }
}

impl ParserContext<'_> {
  /// [Backbone] Parse `DELETE [modifiers] [tables] [FROM [ONLY] table ...] [USING ...] [WHERE ...] [ORDER BY ...] [LIMIT ...] [RETURNING ...]`
  #[inline]
  pub fn parse_delete<D: DialectParser>(&mut self, config: &DeleteConfig) {
    let checkpoint = self.builder.checkpoint();
    self.parse_delete_body_at::<D>(checkpoint, config);
  }

  /// Parse the `DELETE ...` body starting at `checkpoint` (supporting leading `WITH` CTEs)
  #[inline]
  pub(super) fn parse_delete_body_at<D: DialectParser>(
    &mut self,
    checkpoint: usize,
    config: &DeleteConfig,
  ) {
    self.builder.start_node_at(checkpoint);
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordDelete));
    self.eat_next_significant_token::<D>(); // DELETE
    self.parse_repeatable_dispatch::<D>(config.modifiers);

    if self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordFrom) {
      self.parse_delete_from_clause::<D>(config);
    } else {
      // Bare target (`DELETE t WHERE ...`) or MySQL multi-table (`DELETE t1, t2 FROM ...`)
      self.parse_comma_separated_table_references::<D>();
      if self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordFrom) {
        self.parse_delete_from_clause::<D>(config);
      }
    }

    // Post-FROM clauses: USING, WHERE, ORDER BY, LIMIT, RETURNING
    self.parse_unique_dispatch::<D>(config.post_from_clauses);
    self.synchronize_statement_trailing_tokens::<D>();
    self.builder.finish_node(OreqlSyntaxKind::DeleteStatement);
  }

  /// Parse `FROM [modifiers] table_expr [, ...]` inside a `DELETE` statement
  #[inline]
  fn parse_delete_from_clause<D: DialectParser>(&mut self, config: &DeleteConfig) {
    self.builder.start_node();
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordFrom));
    self.eat_next_significant_token::<D>(); // FROM
    self.parse_repeatable_dispatch::<D>(config.from_modifiers);
    D::parse_from_tables(self);
    self.builder.finish_node(OreqlSyntaxKind::FromClause);
  }
}
