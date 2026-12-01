use crate::dialects::parse::context::ParserContext;

impl ParserContext<'_> {
  /// Parse a `CREATE INDEX ...` DDL statement, e.g. `CREATE INDEX idx ON t (col)`
  #[inline]
  pub fn parse_create_index(&mut self) {
    todo!("parse_create_index")
  }
}
