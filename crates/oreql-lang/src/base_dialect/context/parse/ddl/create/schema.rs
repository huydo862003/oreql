use crate::base_dialect::DialectParser;
use crate::base_dialect::context::ParserContext;
use crate::types::SyntaxDispatchTable;
use crate::{OreqlDiagnosticKind, OreqlSyntaxKind};

impl ParserContext<'_> {
  /// [Backbone] Parse `CREATE [1] SCHEMA [2] { name [AUTHORIZATION user] | AUTHORIZATION user } [3]`
  ///
  /// - [1] prefix modifiers, e.g `OR REPLACE`, `TRANSIENT`
  /// - [2] postfix modifiers, e.g `IF NOT EXISTS`
  /// - [3] post-name properties, e.g `OPTIONS (...)`, `WITH (...)`, `COMMENT`, `LOCATION`, `CLONE`
  #[inline]
  pub fn parse_create_schema<D: DialectParser>(&mut self) {
    self.builder.start_node();
    debug_assert!(matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::KeywordCreate | OreqlSyntaxKind::KeywordReplace
    ));
    self.eat_next_significant_token::<D>(); // CREATE / REPLACE

    // [1] prefix modifiers via dispatch
    D::parse_create_schema_prefix_modifier(self);

    self.expect::<D>(
      OreqlSyntaxKind::KeywordSchema,
      OreqlDiagnosticKind::ExpectedToken { expected: "SCHEMA" },
    );

    // [2] postfix modifiers via dispatch
    D::parse_create_schema_postfix_modifier(self);

    // Schema name (optional when `CREATE SCHEMA AUTHORIZATION user`)
    if !self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordAuthorization) {
      D::parse_schema_reference(self);
    }

    // Optional AUTHORIZATION user
    if self.eat_if::<D>(OreqlSyntaxKind::KeywordAuthorization) {
      D::parse_identifier(self);
    }

    // [3] post-name properties via dispatch
    D::parse_create_schema_properties(self);

    self
      .builder
      .finish_node(OreqlSyntaxKind::CreateSchemaStatement);
  }

  /// [Backbone] Parse prefix modifiers before `SCHEMA`, e.g `OR REPLACE`, `TRANSIENT`
  #[inline]
  pub fn parse_create_schema_prefix_modifier<D: DialectParser>(
    &mut self,
    modifiers: &SyntaxDispatchTable,
  ) {
    self.parse_repeatable_dispatch::<D>(modifiers);
  }

  /// [Backbone] Parse postfix modifiers after `SCHEMA`, e.g `IF NOT EXISTS`
  #[inline]
  pub fn parse_create_schema_postfix_modifier<D: DialectParser>(
    &mut self,
    modifiers: &SyntaxDispatchTable,
  ) {
    self.parse_repeatable_dispatch::<D>(modifiers);
  }

  /// [Backbone] Parse post-name properties for `CREATE SCHEMA`
  #[inline]
  pub fn parse_create_schema_properties<D: DialectParser>(
    &mut self,
    properties: &SyntaxDispatchTable,
  ) {
    self.parse_repeatable_dispatch::<D>(properties);
  }
}

#[cfg(test)]
mod tests {
  use crate::assert_tree;

  #[test]
  fn create_schema() {
    assert_tree!(
      "CREATE SCHEMA myschema",
      r#"(CreateSchemaStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordSchema "SCHEMA")
  (SchemaReference
    (Whitespace " ")
    (Identifier "myschema")))"#
    );
  }
}
