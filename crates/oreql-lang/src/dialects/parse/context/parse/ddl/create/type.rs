use crate::dialects::parse::context::ParserContext;

impl ParserContext<'_> {
  /// Parse a `CREATE TYPE ...` DDL statement, e.g. `CREATE TYPE mood AS ENUM ('sad', 'happy')`
  #[inline]
  pub fn parse_create_type(&mut self) {
    todo!("parse_create_type")
  }
}
