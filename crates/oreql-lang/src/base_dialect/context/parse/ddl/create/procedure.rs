//! Backbone parsing methods for `CREATE PROCEDURE`
//!
//! Every public method here corresponds to an overrideable hook on [`DialectParser`](crate::base_dialect::DialectParser)

use crate::base_dialect::DialectParser;
use crate::base_dialect::context::ParserContext;
use crate::{OreqlDiagnosticKind, OreqlSyntaxKind};

impl ParserContext<'_> {
  /// [Backbone] Parse `CREATE [1] PROCEDURE name (params) [2]`
  ///
  /// - [1] prefix modifiers, e.g `OR REPLACE`
  /// - [2] post-params properties, e.g `LANGUAGE lang`, `AS body`
  #[inline]
  pub fn parse_create_procedure<D: DialectParser>(&mut self) {
    self.builder.start_node();
    debug_assert!(matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::KeywordCreate | OreqlSyntaxKind::KeywordReplace
    ));
    // CREATE
    self.eat_next_significant_token::<D>();

    // [1] prefix modifiers
    D::parse_create_procedure_prefix_modifier(self);

    // PROCEDURE
    self.expect::<D>(
      OreqlSyntaxKind::KeywordProcedure,
      OreqlDiagnosticKind::ExpectedToken {
        expected: "PROCEDURE",
      },
    );

    // [2] postfix modifiers, e.g `IF NOT EXISTS`
    D::parse_create_procedure_postfix_modifier(self);

    // Procedure name (can be schema-qualified)
    D::parse_function_reference(self);

    // Parameter list in parentheses
    if self.is_at_significant_kind::<D>(OreqlSyntaxKind::LParen) {
      self.eat_next_significant_token::<D>(); // (
      self.parse_create_routine_params::<D>();
      self.expect::<D>(
        OreqlSyntaxKind::RParen,
        OreqlDiagnosticKind::ExpectedToken { expected: ")" },
      );
    }

    // [2] post-params properties
    D::parse_create_procedure_properties(self);

    self
      .builder
      .finish_node(OreqlSyntaxKind::CreateProcedureStatement);
  }
}

#[cfg(test)]
mod tests {
  use crate::assert_tree;

  #[test]
  fn create_procedure() {
    assert_tree!(
      "CREATE PROCEDURE p() LANGUAGE SQL AS 'INSERT INTO t VALUES (1)'",
      r#"(CreateProcedureStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordProcedure "PROCEDURE")
  (FunctionReference
    (Whitespace " ")
    (Identifier "p"))
  (LParen "(")
  (RParen ")")
  (Whitespace " ")
  (KeywordLanguage "LANGUAGE")
  (Whitespace " ")
  (Identifier "SQL")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (String "'INSERT INTO t VALUES (1)'"))"#
    );
  }
}
