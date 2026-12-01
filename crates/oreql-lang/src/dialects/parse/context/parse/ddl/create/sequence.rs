use crate::dialects::parse::context::ParserContext;

impl ParserContext<'_> {
  /// Parse a `CREATE SEQUENCE ...` DDL statement, e.g. `CREATE SEQUENCE seq START WITH 1`
  #[inline]
  pub fn parse_create_sequence(&mut self) {
    todo!("parse_create_sequence")
  }
}
