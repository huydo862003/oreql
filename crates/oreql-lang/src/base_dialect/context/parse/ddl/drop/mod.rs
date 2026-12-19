//! Backbone parsing methods for `DROP`
//!
//! Every public method here corresponds to an overrideable hook on [`DialectParser`](crate::base_dialect::DialectParser)

use crate::base_dialect::DialectParser;
use crate::base_dialect::context::ParserContext;
use crate::base_dialect::context::parse::ddl::{ObjectHandlerConfig, ObjectTargetKind};
use crate::types::SyntaxDispatchTable;
use crate::{OreqlDiagnosticKind, OreqlSyntaxKind};

impl ParserContext<'_> {
  /// [Backbone] Parse `DROP <object> [1] name [2]` via `drop_objects` dispatch table
  ///
  /// - [1] postfix modifiers, e.g `IF EXISTS`, `CONCURRENTLY`
  /// - [2] post-name properties, e.g `CASCADE`, `RESTRICT`
  #[inline]
  pub fn parse_drop<D: DialectParser>(&mut self, drop_objects: &SyntaxDispatchTable) {
    self.builder.start_node();
    // Consume `DROP` keyword
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordDrop));
    self.eat_next_significant_token::<D>();

    // Dispatch object type (`TABLE`, `MATERIALIZED VIEW`, `INDEX`, etc)
    if let Some((entry, _)) = drop_objects.match_prefix::<D>(self)
      && let Some(parse_fn) = entry.parse_fn
    {
      parse_fn(self);
      return;
    }

    // Emit diagnostic and recover unknown DROP target without duplicate error
    let peek = self.peek_next_significant_token::<D>();
    let start = peek.string.start_byte_offset;
    let end = peek.string.end_byte_offset;
    self.emit_error(
      OreqlDiagnosticKind::ExpectedOneOf {
        expected: "TABLE, VIEW, INDEX, SCHEMA, DATABASE, or other object type",
      },
      start,
      end,
    );
    self.consume_error_tokens_until::<D>(|_| false);
    self.builder.finish_node(OreqlSyntaxKind::ErrorNode);
  }

  /// [Dispatch handler] Parse a `DROP <object_tokens> [IF EXISTS] target [CASCADE|RESTRICT]` body (wired via `drop_objects`)
  #[inline]
  pub fn parse_drop_object<D: DialectParser>(&mut self, config: &ObjectHandlerConfig) {
    debug_assert!(config.prefix_tokens > 0);
    for _ in 0..config.prefix_tokens {
      self.eat_next_significant_token::<D>();
    }

    // [1] postfix modifiers via dispatch (e.g IF EXISTS, CONCURRENTLY)
    D::parse_drop_postfix_modifier(self);

    // Target reference(s)
    match config.target_kind {
      ObjectTargetKind::TableList => self.parse_comma_separated_table_references::<D>(),
      ObjectTargetKind::Table => D::parse_table_reference(self),
      ObjectTargetKind::Schema => D::parse_schema_reference(self),
      ObjectTargetKind::Database => D::parse_database_reference(self),
      ObjectTargetKind::Function => D::parse_function_reference(self),
      ObjectTargetKind::Type => D::parse_type_reference(self),
    }

    // [2] post-name properties via dispatch table
    D::parse_drop_post_name(self);

    self.builder.finish_node(config.node_kind);
  }

  /* Config-driven positions */

  /// [Backbone] Parse postfix modifiers after the DROP object keyword, e.g `IF EXISTS`
  #[inline]
  pub fn parse_drop_postfix_modifier<D: DialectParser>(&mut self, modifiers: &SyntaxDispatchTable) {
    self.parse_repeatable_dispatch::<D>(modifiers);
  }

  /// [Backbone] Parse post-name properties for DROP, e.g `ON table`, `CASCADE`, `RESTRICT`
  #[inline]
  pub fn parse_drop_post_name<D: DialectParser>(&mut self, properties: &SyntaxDispatchTable) {
    self.parse_repeatable_dispatch::<D>(properties);
  }

  /// [Dispatch handler] Parse `CASCADE` or `RESTRICT` wrapped in a DropBehaviorClause node
  #[inline]
  pub(crate) fn parse_drop_behavior_clause<D: DialectParser>(&mut self) {
    self.builder.start_node();
    debug_assert!(matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::KeywordCascade | OreqlSyntaxKind::KeywordRestrict
    ));
    self.eat_next_significant_token::<D>();
    self
      .builder
      .finish_node(OreqlSyntaxKind::DropBehaviorClause);
  }

  /// [Dispatch handler] Parse `ON table` in `DROP INDEX idx ON table` or `DROP TRIGGER trg ON table`
  #[inline]
  pub(crate) fn parse_drop_on_table<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordOn));
    self.eat_next_significant_token::<D>(); // ON
    D::parse_table_reference(self);
  }
}

#[cfg(test)]
mod tests {
  use crate::base_dialect::DialectParser;
  use crate::base_dialect::context::ParserContext;
  use crate::tests::utils::TestBaseDialect;
  use crate::{OreqlDiagnosticKind, OreqlStringPool, assert_tree};

  #[test]
  fn drop_table() {
    assert_tree!(
      "DROP TABLE t",
      r#"(DropTableStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t")))"#
    );
  }

  #[test]
  fn drop_table_if_exists_cascade() {
    assert_tree!(
      "DROP TABLE IF EXISTS t CASCADE",
      r#"(DropTableStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (IfExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (DropBehaviorClause
    (Whitespace " ")
    (KeywordCascade "CASCADE")))"#
    );
  }

  #[test]
  fn drop_materialized_view() {
    assert_tree!(
      "DROP MATERIALIZED VIEW IF EXISTS mv1",
      r#"(DropViewStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordMaterialized "MATERIALIZED")
  (Whitespace " ")
  (KeywordView "VIEW")
  (IfExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (TableReference
    (Whitespace " ")
    (Identifier "mv1")))"#
    );
  }

  #[test]
  fn drop_multiple_tables() {
    assert_tree!(
      "DROP TABLE t1, t2",
      r#"(DropTableStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t1"))
  (Comma ",")
  (TableReference
    (Whitespace " ")
    (Identifier "t2")))"#
    );
  }

  #[test]
  fn drop_database() {
    assert_tree!(
      "DROP DATABASE mydb",
      r#"(DropDatabaseStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordDatabase "DATABASE")
  (DatabaseReference
    (Whitespace " ")
    (Identifier "mydb")))"#
    );
  }

  #[test]
  fn drop_function() {
    assert_tree!(
      "DROP FUNCTION my_func",
      r#"(DropFunctionStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordFunction "FUNCTION")
  (FunctionReference
    (Whitespace " ")
    (Identifier "my_func")))"#
    );
  }

  #[test]
  fn drop_unknown_object_emits_diagnostic() {
    let pool = OreqlStringPool::new("DROP FOOBAR t");
    let mut ctx = ParserContext::new(&pool);
    TestBaseDialect::parse_statement(&mut ctx);
    assert_eq!(
      ctx
        .diagnostics
        .iter()
        .map(|diag| &diag.kind)
        .collect::<Vec<_>>(),
      vec![&OreqlDiagnosticKind::ExpectedOneOf {
        expected: "TABLE, VIEW, INDEX, SCHEMA, DATABASE, or other object type",
      }]
    );
  }

  #[test]
  fn drop_index_on_table() {
    assert_tree!(
      "DROP INDEX idx ON t CASCADE",
      r#"(DropIndexStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (TableReference
    (Whitespace " ")
    (Identifier "idx"))
  (Whitespace " ")
  (KeywordOn "ON")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (DropBehaviorClause
    (Whitespace " ")
    (KeywordCascade "CASCADE")))"#
    );
  }

  #[test]
  fn drop_schema_uses_schema_reference() {
    assert_tree!(
      "DROP SCHEMA IF EXISTS s CASCADE",
      r#"(DropSchemaStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordSchema "SCHEMA")
  (IfExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (SchemaReference
    (Whitespace " ")
    (Identifier "s"))
  (DropBehaviorClause
    (Whitespace " ")
    (KeywordCascade "CASCADE")))"#
    );
  }
}
