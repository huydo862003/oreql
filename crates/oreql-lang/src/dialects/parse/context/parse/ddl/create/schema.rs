use crate::dialects::parse::context::ParserContext;

impl ParserContext<'_> {
  /// Parse a `CREATE SCHEMA ...` DDL statement, e.g. `CREATE SCHEMA s`
  #[inline]
  pub fn parse_create_schema(&mut self) {
    todo!("parse_create_schema")
  }
}
