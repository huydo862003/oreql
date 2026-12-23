use crate::OreqlSyntaxKind;
use crate::base_dialect::DialectParser;
use crate::base_dialect::context::ParserContext;

impl ParserContext<'_> {
  /// [Backbone] Parse `CREATE DOMAIN name AS data_type [DEFAULT expr] [NOT NULL | NULL] [CHECK (expr)]`
  ///
  /// SQL standard mandatory feature T191
  #[inline]
  pub fn parse_create_domain<D: DialectParser>(&mut self) {
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // CREATE
    self.eat_next_significant_token::<D>(); // DOMAIN
    D::parse_name_reference(self);
    // AS data_type
    if self.eat_if::<D>(OreqlSyntaxKind::KeywordAs) {
      D::parse_data_type(self);
    }
    // Domain constraints loop: DEFAULT, NOT NULL, NULL, CONSTRAINT name, CHECK
    loop {
      if self.eat_if::<D>(OreqlSyntaxKind::KeywordDefault) {
        D::parse_expression(self);
      } else if self.eat_if::<D>(OreqlSyntaxKind::KeywordNot) {
        self.eat_if::<D>(OreqlSyntaxKind::KeywordNull);
      } else if self.eat_if::<D>(OreqlSyntaxKind::KeywordNull) {
        // consumed
      } else if self.eat_if::<D>(OreqlSyntaxKind::KeywordConstraint) {
        D::parse_identifier(self);
      } else if self.eat_if::<D>(OreqlSyntaxKind::KeywordCheck) {
        D::parse_expression(self);
      } else {
        break;
      }
    }
    self
      .builder
      .finish_node(OreqlSyntaxKind::CreateDomainStatement);
  }
}
