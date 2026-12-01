use crate::dialects::parse::context::ParserContext;

impl ParserContext<'_> {
  /// Parse a `CREATE DATABASE ...` DDL statement, e.g. `CREATE DATABASE db`
  #[inline]
  pub fn parse_create_database(&mut self) {
    todo!("parse_create_database")
  }
}
