//! Backbone parsing methods for `TRUNCATE`
//!
//! Every public method here corresponds to an overrideable hook on [`DialectParser`](crate::base_dialect::DialectParser)

use crate::OreqlSyntaxKind;
use crate::base_dialect::DialectParser;
use crate::base_dialect::context::ParserContext;
use crate::types::SyntaxDispatchTable;

impl ParserContext<'_> {
  /// [Backbone] Parse `TRUNCATE [TABLE] [1] name [, name ...] [2]`
  ///
  /// - [1] postfix modifiers, e.g `IF EXISTS`, `ONLY`
  /// - [2] post-name properties, e.g `CASCADE`, `RESTRICT`
  #[inline]
  pub fn parse_truncate<D: DialectParser>(&mut self) {
    self.builder.start_node();
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordTruncate));
    self.eat_next_significant_token::<D>(); // TRUNCATE

    // Optional TABLE keyword (high-consensus, eaten directly)
    self.eat_if::<D>(OreqlSyntaxKind::KeywordTable);

    // [1] postfix modifiers via dispatch table (e.g IF EXISTS, ONLY)
    D::parse_truncate_postfix_modifier(self);

    // Comma-separated table references
    self.parse_comma_separated_table_references::<D>();

    // [2] post-name properties via dispatch table
    D::parse_truncate_post_name(self);

    self
      .builder
      .finish_node(OreqlSyntaxKind::TruncateTableStatement);
  }

  /* Config-driven positions */

  /// [Backbone] Parse postfix modifiers after `TRUNCATE [TABLE]`, e.g `IF EXISTS`, `ONLY`
  #[inline]
  pub fn parse_truncate_postfix_modifier<D: DialectParser>(
    &mut self,
    modifiers: &SyntaxDispatchTable,
  ) {
    self.parse_repeatable_dispatch::<D>(modifiers);
  }

  /// [Backbone] Parse post-name properties for TRUNCATE, e.g `CASCADE`, `RESTRICT`
  #[inline]
  pub fn parse_truncate_post_name<D: DialectParser>(&mut self, properties: &SyntaxDispatchTable) {
    self.parse_repeatable_dispatch::<D>(properties);
  }
}

#[cfg(test)]
mod tests {
  use crate::assert_tree;

  #[test]
  fn truncate_table() {
    assert_tree!(
      "TRUNCATE TABLE t",
      r#"(TruncateTableStatement
  (KeywordTruncate "TRUNCATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t")))"#
    );
  }

  #[test]
  fn truncate_multiple() {
    assert_tree!(
      "TRUNCATE t, u",
      r#"(TruncateTableStatement
  (KeywordTruncate "TRUNCATE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Comma ",")
  (TableReference
    (Whitespace " ")
    (Identifier "u")))"#
    );
  }

  #[test]
  fn truncate_keyword_as_table_name() {
    assert_tree!(
      "TRUNCATE TABLE access",
      r#"(TruncateTableStatement
  (KeywordTruncate "TRUNCATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (KeywordAccess "access")))"#
    );
  }

  #[test]
  fn truncate_keyword_forward_as_table_name() {
    assert_tree!(
      "TRUNCATE forward, backward",
      r#"(TruncateTableStatement
  (KeywordTruncate "TRUNCATE")
  (TableReference
    (Whitespace " ")
    (KeywordForward "forward"))
  (Comma ",")
  (TableReference
    (Whitespace " ")
    (KeywordBackward "backward")))"#
    );
  }
}
