use crate::dialects::parse::DialectParser;
use crate::dialects::parse::context::ParserContext;

impl<D: DialectParser> ParserContext<'_, D> {
  /// Parse a `CREATE INDEX ...` DDL statement, e.g. `CREATE INDEX idx ON t (col)`
  #[inline]
  pub fn parse_create_index(&mut self) {
    todo!("parse_create_index")
  }
}
