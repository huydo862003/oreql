use crate::dialects::parse::DialectParser;
use crate::dialects::parse::context::ParserContext;

impl<D: DialectParser> ParserContext<'_, D> {
  /// Parse a `CREATE DATABASE ...` DDL statement, e.g. `CREATE DATABASE db`
  #[inline]
  pub fn parse_create_database(&mut self) {
    todo!("parse_create_database")
  }
}
