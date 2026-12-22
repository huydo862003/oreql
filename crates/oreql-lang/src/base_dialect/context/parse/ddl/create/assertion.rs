use crate::OreqlSyntaxKind;
use crate::base_dialect::DialectParser;
use crate::base_dialect::context::ParserContext;

impl ParserContext<'_> {
  /// [Backbone] Parse `CREATE ASSERTION name CHECK (condition) [NOT DEFERRABLE | DEFERRABLE [INITIALLY DEFERRED | IMMEDIATE]]`
  ///
  /// ISO SQL mandatory feature. Assertions are schema-level CHECK constraints
  /// that apply to the whole database state, not to individual rows
  pub fn parse_create_assertion<D: DialectParser>(&mut self) {
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // CREATE
    self.eat_next_significant_token::<D>(); // ASSERTION
    D::parse_name_reference(self);
    // CHECK (condition)
    if self.eat_if::<D>(OreqlSyntaxKind::KeywordCheck) {
      D::parse_expression(self);
    }
    // Optional deferrability clause: [NOT] DEFERRABLE [INITIALLY DEFERRED | IMMEDIATE]
    if matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::KeywordNot | OreqlSyntaxKind::KeywordDeferrable
    ) {
      self.parse_deferability_clause::<D>();
    }
    if self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordInitially) {
      self.parse_initially_clause::<D>();
    }
    self
      .builder
      .finish_node(OreqlSyntaxKind::CreateAssertionStatement);
  }
}
