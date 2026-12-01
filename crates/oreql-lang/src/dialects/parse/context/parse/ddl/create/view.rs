use crate::dialects::parse::context::ParserContext;

impl ParserContext<'_> {
  /// Parse a `CREATE VIEW ...` DDL statement, e.g. `CREATE VIEW v AS SELECT 1`
  #[inline]
  pub fn parse_create_view(&mut self) {
    todo!("parse_create_view")
  }
}
