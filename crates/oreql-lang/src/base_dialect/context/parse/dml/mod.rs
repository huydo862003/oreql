mod delete;
mod insert;
mod merge;
mod select;
mod update;
pub use delete::DeleteConfig;
pub use insert::InsertConfig;
pub use merge::MergeConfig;
pub use select::{FromTablesConfig, SelectConfig, SelectItemConfig, WithClauseConfig};
pub use update::UpdateConfig;

use crate::base_dialect::DialectParser;
use crate::base_dialect::context::ParserContext;
use crate::types::SyntaxDispatchTable;
use crate::{OreqlDiagnosticKind, OreqlSyntaxKind};

#[derive(Clone, Copy)]
pub struct DmlQueryConfig<'a> {
  pub set_operation_modifiers: &'a SyntaxDispatchTable,
  pub set_operation_post_clauses: &'a SyntaxDispatchTable,
}

impl DmlQueryConfig<'static> {
  /// Construct a `DmlQueryConfig` from a dialect's parser config
  #[inline]
  pub fn from_dialect<D: DialectParser>() -> Self {
    let config = D::parser_config();
    Self {
      set_operation_modifiers: &config.set_operation_modifiers,
      set_operation_post_clauses: &config.set_operation_post_clauses,
    }
  }
}

#[derive(Clone, Copy)]
pub struct WithStatementConfig<'a> {
  pub select: SelectConfig<'a>,
  pub query: DmlQueryConfig<'a>,
  pub insert: InsertConfig<'a>,
  pub update: UpdateConfig<'a>,
  pub delete: DeleteConfig<'a>,
  pub merge: MergeConfig<'a>,
}

impl WithStatementConfig<'static> {
  /// Construct a `WithStatementConfig` from a dialect's parser config
  #[inline]
  pub fn from_dialect<D: DialectParser>() -> Self {
    Self {
      select: SelectConfig::from_dialect::<D>(),
      query: DmlQueryConfig::from_dialect::<D>(),
      insert: InsertConfig::from_dialect::<D>(),
      update: UpdateConfig::from_dialect::<D>(),
      delete: DeleteConfig::from_dialect::<D>(),
      merge: MergeConfig::from_dialect::<D>(),
    }
  }
}

impl ParserContext<'_> {
  /// [Backbone] Parse a `WITH ...` CTE-prefixed DML statement (`SELECT`, `INSERT`, `UPDATE`, `DELETE`, `MERGE`)
  #[inline]
  pub fn parse_with_statement<D: DialectParser>(&mut self, config: &WithStatementConfig) {
    let checkpoint = self.builder.checkpoint();
    // Leading WITH clause
    D::parse_with_clause(self);
    // Following DML statement sharing the WITH clause at `checkpoint`
    match self.next_significant_kind::<D>() {
      OreqlSyntaxKind::KeywordInsert | OreqlSyntaxKind::KeywordReplace => {
        self.parse_insert_body_at::<D>(checkpoint, &config.insert);
      }
      OreqlSyntaxKind::KeywordUpdate => {
        self.parse_update_body_at::<D>(checkpoint, &config.update);
      }
      OreqlSyntaxKind::KeywordDelete => {
        self.parse_delete_body_at::<D>(checkpoint, &config.delete);
      }
      OreqlSyntaxKind::KeywordMerge => {
        self.parse_merge_body_at::<D>(checkpoint, &config.merge);
      }
      _ => {
        self.parse_select_body_at::<D>(checkpoint, &config.select);
        self.parse_trailing_set_operations::<D>(checkpoint, &config.query);
      }
    }
  }

  /// [Backbone] Parse a query statement (`SELECT`, `WITH ...`, `VALUES`, `FROM ...`, `(...)`) followed by optional set operations
  #[inline]
  pub fn parse_dml_query_statement<D: DialectParser>(&mut self, config: &DmlQueryConfig) {
    let kind = self.next_significant_kind::<D>();
    let set_operation_checkpoint = self.builder.checkpoint();
    if kind == OreqlSyntaxKind::KeywordWith {
      D::parse_with_statement(self);
      return;
    }
    self.parse_query_primary::<D>();
    self.parse_trailing_set_operations::<D>(set_operation_checkpoint, config);
  }

  /// Parse a single query arm (`SELECT ...`, `FROM ...`, `VALUES ...`, or `(query)`) without consuming trailing set operations
  #[inline]
  fn parse_query_primary<D: DialectParser>(&mut self) {
    match self.next_significant_kind::<D>() {
      OreqlSyntaxKind::KeywordSelect | OreqlSyntaxKind::KeywordFrom => D::parse_select(self),
      OreqlSyntaxKind::KeywordValues => {
        self.builder.start_node();
        D::parse_values_clause(self);
        self.parse_unique_dispatch::<D>(&D::parser_config().set_operation_post_clauses);
        self.builder.finish_node(OreqlSyntaxKind::SelectStatement);
      }
      OreqlSyntaxKind::LParen => {
        self.builder.start_node();
        self.eat_next_significant_token::<D>(); // (
        D::parse_dml_query_statement(self);
        self.expect::<D>(
          OreqlSyntaxKind::RParen,
          OreqlDiagnosticKind::ExpectedToken { expected: ")" },
        );
        self
          .builder
          .finish_node(OreqlSyntaxKind::SubqueryExpression);
      }
      _ => D::parse_select(self),
    }
  }

  /// Wrap trailing `UNION`, `INTERSECT`, or `EXCEPT` chains (plus trailing `ORDER BY`/`LIMIT`/`OFFSET`/`FETCH`) starting at `checkpoint`
  #[inline]
  fn parse_trailing_set_operations<D: DialectParser>(
    &mut self,
    checkpoint: usize,
    config: &DmlQueryConfig,
  ) {
    while matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::KeywordUnion
        | OreqlSyntaxKind::KeywordIntersect
        | OreqlSyntaxKind::KeywordExcept
    ) {
      let node_kind = match self.next_significant_kind::<D>() {
        OreqlSyntaxKind::KeywordUnion => OreqlSyntaxKind::UnionExpression,
        OreqlSyntaxKind::KeywordIntersect => OreqlSyntaxKind::IntersectExpression,
        _ => OreqlSyntaxKind::ExceptExpression,
      };
      self.builder.start_node_at(checkpoint);
      self.eat_next_significant_token::<D>(); // UNION / INTERSECT / EXCEPT
      if matches!(
        self.next_significant_kind::<D>(),
        OreqlSyntaxKind::KeywordAll | OreqlSyntaxKind::KeywordDistinct
      ) {
        self.builder.start_node();
        self.eat_next_significant_token::<D>();
        self.builder.finish_node(OreqlSyntaxKind::SetQuantifier);
      }
      self.parse_repeatable_dispatch::<D>(config.set_operation_modifiers);
      self.parse_query_primary::<D>();
      // Trailing ORDER BY / LIMIT / OFFSET / FETCH / FOR UPDATE applying to the combined set operation
      self.parse_unique_dispatch::<D>(config.set_operation_post_clauses);
      self.builder.finish_node(node_kind);
    }
  }
}
