use crate::dialects::parse::context::ParserContext;

impl ParserContext<'_> {
  /// Parse a `CREATE FUNCTION ...` DDL statement, e.g. `CREATE FUNCTION f() RETURNS INT`
  #[inline]
  pub fn parse_create_function(&mut self) {
    todo!("parse_create_function")
  }
}
