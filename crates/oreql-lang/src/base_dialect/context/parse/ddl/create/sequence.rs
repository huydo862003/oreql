//! Backbone parsing methods for `CREATE SEQUENCE`
//!
//! Every public method here corresponds to an overrideable hook on [`DialectParser`](crate::base_dialect::DialectParser)

use crate::base_dialect::DialectParser;
use crate::base_dialect::context::ParserContext;
use crate::types::SyntaxDispatchTable;
use crate::{OreqlDiagnosticKind, OreqlSyntaxKind};

impl ParserContext<'_> {
  /// [Backbone] Parse `CREATE [1] SEQUENCE [2] name [3]`
  ///
  /// - [1] prefix modifiers, e.g `OR REPLACE`, `TEMP`, `TEMPORARY`, `UNLOGGED`
  /// - [2] postfix modifiers, e.g `IF NOT EXISTS`
  /// - [3] sequence properties, e.g `AS BIGINT`, `START WITH 1`, `CACHE 20`
  #[inline]
  pub fn parse_create_sequence<D: DialectParser>(&mut self) {
    self.builder.start_node();
    debug_assert!(matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::KeywordCreate | OreqlSyntaxKind::KeywordReplace
    ));
    // Consume `CREATE` and parse prefix modifiers
    self.eat_next_significant_token::<D>();
    D::parse_create_sequence_prefix_modifier(self);

    // Expect `SEQUENCE` and parse postfix modifiers
    self.expect::<D>(
      OreqlSyntaxKind::KeywordSequence,
      OreqlDiagnosticKind::ExpectedToken {
        expected: "SEQUENCE",
      },
    );
    D::parse_create_sequence_postfix_modifier(self);

    // Parse sequence name and properties via dispatch table
    D::parse_name_reference(self);
    D::parse_create_sequence_properties(self);

    self
      .builder
      .finish_node(OreqlSyntaxKind::CreateSequenceStatement);
  }

  /* Config-driven positions */

  /// [Backbone] Parse prefix modifiers before `SEQUENCE`, e.g `OR REPLACE`, `TEMP`, `UNLOGGED`
  #[inline]
  pub fn parse_create_sequence_prefix_modifier<D: DialectParser>(
    &mut self,
    modifiers: &SyntaxDispatchTable,
  ) {
    self.parse_dispatch::<D>(modifiers);
  }

  /// [Backbone] Parse postfix modifiers after `SEQUENCE`, e.g `IF NOT EXISTS`
  #[inline]
  pub fn parse_create_sequence_postfix_modifier<D: DialectParser>(
    &mut self,
    modifiers: &SyntaxDispatchTable,
  ) {
    self.parse_dispatch::<D>(modifiers);
  }

  /// [Backbone] Parse sequence properties, e.g `AS BIGINT`, `START WITH 1`, `CACHE 20`
  #[inline]
  pub fn parse_create_sequence_properties<D: DialectParser>(
    &mut self,
    properties: &SyntaxDispatchTable,
  ) {
    self.parse_dispatch::<D>(properties);
  }

  /* Dispatch handlers */

  /// [Dispatch handler] `AS data_type`
  #[inline]
  pub(crate) fn parse_sequence_as_type<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordAs));
    self.eat_next_significant_token::<D>(); // AS
    D::parse_data_type(self);
  }

  /// [Dispatch handler] `START WITH [=] n`
  #[inline]
  pub(crate) fn parse_sequence_start_with<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordStartWith));
    self.eat_next_significant_token::<D>(); // START WITH (compound keyword)
    self.eat_if::<D>(OreqlSyntaxKind::Eq);
    D::parse_expression(self);
  }

  /// [Dispatch handler] `CACHE n`
  #[inline]
  pub(crate) fn parse_sequence_cache<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordCache));
    self.eat_next_significant_token::<D>(); // CACHE
    D::parse_expression(self);
  }

  /// [Dispatch handler] `NO <option>` (e.g `NO MINVALUE`, `NO MAXVALUE`, `NO CYCLE`)
  #[inline]
  pub(crate) fn parse_sequence_no_option<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordNo));
    self.eat_next_significant_token::<D>(); // NO
    let next = self.next_significant_kind::<D>();
    if matches!(
      next,
      OreqlSyntaxKind::Eof | OreqlSyntaxKind::Semicolon | OreqlSyntaxKind::CustomStatementDelimiter
    ) {
      let peek = self.peek_next_significant_token::<D>();
      let start = peek.string.start_byte_offset;
      let end = peek.string.end_byte_offset;
      self.emit_error(
        OreqlDiagnosticKind::ExpectedOneOf {
          expected: "MINVALUE, MAXVALUE, or CYCLE",
        },
        start,
        end,
      );
    } else {
      self.eat_next_significant_token::<D>();
    }
  }

  /// [Dispatch handler] `INCREMENT [BY | =] n`
  #[inline]
  pub(crate) fn parse_sequence_increment<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordIncrement));
    self.eat_next_significant_token::<D>(); // INCREMENT
    if !self.eat_if::<D>(OreqlSyntaxKind::KeywordBy) {
      self.eat_if::<D>(OreqlSyntaxKind::Eq);
    }
    D::parse_expression(self);
  }

  /// [Dispatch handler] `MINVALUE n`
  #[inline]
  pub(crate) fn parse_sequence_minvalue<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordMinvalue));
    self.eat_next_significant_token::<D>(); // MINVALUE
    D::parse_expression(self);
  }

  /// [Dispatch handler] `MAXVALUE n`
  #[inline]
  pub(crate) fn parse_sequence_maxvalue<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordMaxvalue));
    self.eat_next_significant_token::<D>(); // MAXVALUE
    D::parse_expression(self);
  }

  /// [Dispatch handler] `CYCLE`
  #[inline]
  pub(crate) fn parse_sequence_cycle<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordCycle));
    self.eat_next_significant_token::<D>(); // CYCLE
  }

  /// [Dispatch handler] `OWNED BY col_reference`
  #[inline]
  pub(crate) fn parse_sequence_owned_by<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordOwned));
    self.eat_next_significant_token::<D>(); // OWNED
    self.expect::<D>(
      OreqlSyntaxKind::KeywordBy,
      OreqlDiagnosticKind::ExpectedToken { expected: "BY" },
    );
    D::parse_name_reference(self);
  }
}

#[cfg(test)]
#[allow(non_snake_case)]
mod tests {
  use crate::assert_tree;

  #[test]
  fn create_sequence__should_parse() {
    assert_tree!(
      "CREATE SEQUENCE seq START WITH 1",
      r#"(CreateSequenceStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordSequence "SEQUENCE")
  (Whitespace " ")
  (Identifier "seq")
  (Whitespace " ")
  (KeywordStartWith "START WITH")
  (NumberLiteral
    (Whitespace " ")
    (Number "1")))"#
    );
  }

  #[test]
  fn create_sequence_full__should_parse() {
    assert_tree!(
      "CREATE SEQUENCE seq INCREMENT BY 10 START WITH 100 MINVALUE 1 MAXVALUE 1000 CYCLE",
      r#"(CreateSequenceStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordSequence "SEQUENCE")
  (Whitespace " ")
  (Identifier "seq")
  (Whitespace " ")
  (KeywordIncrement "INCREMENT")
  (Whitespace " ")
  (KeywordBy "BY")
  (NumberLiteral
    (Whitespace " ")
    (Number "10"))
  (Whitespace " ")
  (KeywordStartWith "START WITH")
  (NumberLiteral
    (Whitespace " ")
    (Number "100"))
  (Whitespace " ")
  (KeywordMinvalue "MINVALUE")
  (NumberLiteral
    (Whitespace " ")
    (Number "1"))
  (Whitespace " ")
  (KeywordMaxvalue "MAXVALUE")
  (NumberLiteral
    (Whitespace " ")
    (Number "1000"))
  (Whitespace " ")
  (KeywordCycle "CYCLE"))"#
    );
  }

  #[test]
  fn create_sequence_cache__should_parse() {
    assert_tree!(
      "CREATE SEQUENCE seq CACHE 20",
      r#"(CreateSequenceStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordSequence "SEQUENCE")
  (Whitespace " ")
  (Identifier "seq")
  (Whitespace " ")
  (KeywordCache "CACHE")
  (NumberLiteral
    (Whitespace " ")
    (Number "20")))"#
    );
  }

  #[test]
  fn create_sequence_if_not_exists__should_parse() {
    assert_tree!(
      "CREATE SEQUENCE IF NOT EXISTS seq",
      r#"(CreateSequenceStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordSequence "SEQUENCE")
  (IfNotExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordNot "NOT")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (Whitespace " ")
  (Identifier "seq"))"#
    );
  }

  #[test]
  fn create_unlogged_sequence_as_bigint__should_parse() {
    assert_tree!(
      "CREATE UNLOGGED SEQUENCE IF NOT EXISTS s AS BIGINT START WITH 1 INCREMENT = 2",
      r#"(CreateSequenceStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordUnlogged "UNLOGGED")
  (Whitespace " ")
  (KeywordSequence "SEQUENCE")
  (IfNotExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordNot "NOT")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (Whitespace " ")
  (Identifier "s")
  (Whitespace " ")
  (KeywordAs "AS")
  (DataType
    (Whitespace " ")
    (KeywordBigint "BIGINT"))
  (Whitespace " ")
  (KeywordStartWith "START WITH")
  (NumberLiteral
    (Whitespace " ")
    (Number "1"))
  (Whitespace " ")
  (KeywordIncrement "INCREMENT")
  (Whitespace " ")
  (Eq "=")
  (NumberLiteral
    (Whitespace " ")
    (Number "2")))"#
    );
  }
}
