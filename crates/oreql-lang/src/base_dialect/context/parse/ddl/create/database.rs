use crate::base_dialect::DialectParser;
use crate::base_dialect::context::ParserContext;
use crate::types::SyntaxDispatchTable;
use crate::{OreqlDiagnosticKind, OreqlSyntaxKind};

impl ParserContext<'_> {
  /// [Backbone] Parse `CREATE [1] DATABASE [2] name [3]`
  ///
  /// - [1] prefix modifiers, e.g `OR REPLACE`, `TRANSIENT`
  /// - [2] postfix modifiers, e.g `IF NOT EXISTS`
  /// - [3] post-name properties, e.g `WITH ...`, `ENCODING`, `COMMENT`, `LOCATION`, `OPTIONS`, `CLONE`
  #[inline]
  pub fn parse_create_database<D: DialectParser>(&mut self) {
    self.builder.start_node();
    debug_assert!(matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::KeywordCreate | OreqlSyntaxKind::KeywordReplace
    ));
    self.eat_next_significant_token::<D>(); // CREATE / REPLACE

    // [1] prefix modifiers via dispatch
    D::parse_create_database_prefix_modifier(self);

    self.expect::<D>(
      OreqlSyntaxKind::KeywordDatabase,
      OreqlDiagnosticKind::ExpectedToken {
        expected: "DATABASE",
      },
    );

    // [2] postfix modifiers via dispatch
    D::parse_create_database_postfix_modifier(self);

    // Database name
    D::parse_database_reference(self);

    // [3] post-name properties via dispatch
    D::parse_create_database_properties(self);

    self
      .builder
      .finish_node(OreqlSyntaxKind::CreateDatabaseStatement);
  }

  /// [Backbone] Parse prefix modifiers before `DATABASE`, e.g `OR REPLACE`, `TRANSIENT`
  #[inline]
  pub fn parse_create_database_prefix_modifier<D: DialectParser>(
    &mut self,
    modifiers: &SyntaxDispatchTable,
  ) {
    self.parse_repeatable_dispatch::<D>(modifiers);
  }

  /// [Backbone] Parse postfix modifiers after `DATABASE`, e.g `IF NOT EXISTS`
  #[inline]
  pub fn parse_create_database_postfix_modifier<D: DialectParser>(
    &mut self,
    modifiers: &SyntaxDispatchTable,
  ) {
    self.parse_repeatable_dispatch::<D>(modifiers);
  }

  /// [Backbone] Parse post-name properties for `CREATE DATABASE`
  #[inline]
  pub fn parse_create_database_properties<D: DialectParser>(
    &mut self,
    properties: &SyntaxDispatchTable,
  ) {
    self.parse_repeatable_dispatch::<D>(properties);
  }

  /// [Dispatch handler] Parse `<keyword> [=] expr` property (e.g `ENCODING [=] 'UTF8'`, `COMMENT [=] '...'`, `LOCATION '...'`)
  #[inline]
  pub(crate) fn parse_ddl_keyword_eq_expression<D: DialectParser>(&mut self) {
    self.eat_next_significant_token::<D>();
    self.eat_if::<D>(OreqlSyntaxKind::Eq);
    D::parse_expression(self);
  }

  /// [Dispatch handler] Parse `<keyword> [=] ident` property (e.g `COLLATE [=] utf8mb4_bin`)
  #[inline]
  pub(crate) fn parse_ddl_keyword_eq_identifier<D: DialectParser>(&mut self) {
    self.eat_next_significant_token::<D>();
    self.eat_if::<D>(OreqlSyntaxKind::Eq);
    D::parse_identifier(self);
  }

  /// [Dispatch handler] Parse `OPTIONS (key = val, ...)` or `WITH (key = val, ...)` or `TBLPROPERTIES (...)`
  #[inline]
  pub(crate) fn parse_ddl_parenthesized_options<D: DialectParser>(&mut self) {
    self.eat_next_significant_token::<D>();
    self.parse_parenthesized_key_value_options::<D>();
  }

  /// [Dispatch handler] Parse `CLONE <table_ref>`
  #[inline]
  pub(crate) fn parse_ddl_clone_target<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordClone));
    self.eat_next_significant_token::<D>(); // CLONE
    D::parse_table_reference(self);
  }
}

#[cfg(test)]
mod tests {
  use crate::assert_tree;

  #[test]
  fn create_database() {
    assert_tree!(
      "CREATE DATABASE mydb",
      r#"(CreateDatabaseStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordDatabase "DATABASE")
  (DatabaseReference
    (Whitespace " ")
    (Identifier "mydb")))"#
    );
  }

  #[test]
  fn create_database_if_not_exists() {
    assert_tree!(
      "CREATE DATABASE IF NOT EXISTS mydb",
      r#"(CreateDatabaseStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordDatabase "DATABASE")
  (IfNotExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordNot "NOT")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (DatabaseReference
    (Whitespace " ")
    (Identifier "mydb")))"#
    );
  }

  #[test]
  fn create_database_with_properties() {
    assert_tree!(
      "CREATE TRANSIENT DATABASE IF NOT EXISTS db COMMENT = 'test' LOCATION '/data'",
      r#"(CreateDatabaseStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTransient "TRANSIENT")
  (Whitespace " ")
  (KeywordDatabase "DATABASE")
  (IfNotExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordNot "NOT")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (DatabaseReference
    (Whitespace " ")
    (Identifier "db"))
  (Whitespace " ")
  (KeywordComment "COMMENT")
  (Whitespace " ")
  (Eq "=")
  (StringLiteral
    (Whitespace " ")
    (String "'test'"))
  (Whitespace " ")
  (KeywordLocation "LOCATION")
  (StringLiteral
    (Whitespace " ")
    (String "'/data'")))"#
    );
  }
}
