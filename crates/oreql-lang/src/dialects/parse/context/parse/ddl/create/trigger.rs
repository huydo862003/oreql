use crate::dialects::parse::context::ParserContext;

impl ParserContext<'_> {
  /// Parse a `CREATE TRIGGER ...` DDL statement, e.g. `CREATE TRIGGER trg AFTER INSERT ON t`
  #[inline]
  pub fn parse_create_trigger(&mut self) {
    todo!("parse_create_trigger")
  }
}
