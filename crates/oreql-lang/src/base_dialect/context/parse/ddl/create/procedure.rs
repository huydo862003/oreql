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
    D::parse_name_reference(self);

    // Parameter list in parentheses
    if self.is_at_significant_kind::<D>(OreqlSyntaxKind::LParen) {
      self.eat_next_significant_token::<D>(); // (
      self.parse_create_routine_params::<D>();
      self.expect::<D>(
        OreqlSyntaxKind::RParen,
        OreqlDiagnosticKind::ExpectedToken { expected: ")" },
      );
    } else if self.is_at_significant_kind::<D>(OreqlSyntaxKind::Parameter) {
      self.parse_create_routine_params::<D>();
    }

    // [2] post-params properties
    D::parse_create_procedure_properties(self);

    self
      .builder
      .finish_node(OreqlSyntaxKind::CreateProcedureStatement);
  }

  /// Parse a `BEGIN ... END` block inside `CREATE PROCEDURE`, parsing statements until `END`
  #[inline]
  pub fn parse_procedure_begin_end_block<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordBegin));
    self.eat_next_significant_token::<D>(); // BEGIN
    loop {
      let next = self.next_significant_kind::<D>();
      if matches!(
        next,
        OreqlSyntaxKind::Eof | OreqlSyntaxKind::CustomStatementDelimiter
      ) {
        let peek = self.peek_next_significant_token::<D>();
        let start = peek.string.start_byte_offset;
        let end = peek.string.end_byte_offset;
        self.emit_error(
          OreqlDiagnosticKind::ExpectedToken { expected: "END" },
          start,
          end,
        );
        break;
      }
      if next == OreqlSyntaxKind::KeywordEnd {
        self.eat_next_significant_token::<D>(); // END
        break;
      }
      if next == OreqlSyntaxKind::KeywordBegin {
        self.parse_procedure_begin_end_block::<D>();
        continue;
      }
      if next == OreqlSyntaxKind::Semicolon {
        self.eat_next_significant_token::<D>();
        continue;
      }
      D::parse_statement(self);
    }
  }
}

#[cfg(test)]
#[allow(non_snake_case)]
mod tests {
  use crate::assert_tree;

  #[test]
  fn create_procedure__should_parse() {
    assert_tree!(
      "CREATE PROCEDURE p() LANGUAGE SQL AS 'INSERT INTO t VALUES (1)'",
      r#"(CreateProcedureStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordProcedure "PROCEDURE")
  (Whitespace " ")
  (Identifier "p")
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
