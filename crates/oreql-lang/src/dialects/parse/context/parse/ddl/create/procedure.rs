use crate::dialects::parse::context::ParserContext;

impl ParserContext<'_> {
  /// Parse a `CREATE PROCEDURE ...` DDL statement, e.g. `CREATE PROCEDURE p() BEGIN ... END`
  #[inline]
  pub fn parse_create_procedure(&mut self) {
    todo!("parse_create_procedure")
  }
}
