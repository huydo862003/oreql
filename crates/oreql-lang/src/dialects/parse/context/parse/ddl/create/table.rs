use crate::dialects::parse::DialectParser;
use crate::dialects::parse::context::ParserContext;

impl<D: DialectParser> ParserContext<'_, D> {
  /// Parse `CREATE [pre-table] TABLE [post-table] (...)`,
  /// e.g. `CREATE OR REPLACE TEMPORARY TABLE IF NOT EXISTS t (id INT)`
  #[inline]
  pub(super) fn parse_create_table(&mut self) {
    D::parse_create_pre_table(self);
    D::parse_create_post_table(self);
    D::parse_create_table_body(self);
  }

  /// Parse modifiers before `TABLE`,
  /// e.g. `CREATE [OR REPLACE] [TEMPORARY | VOLATILE | GLOBAL]`
  #[inline]
  pub fn parse_create_pre_table(&mut self) {
    todo!("parse_create_pre_table")
  }

  /// Parse clauses after `TABLE` and before the body,
  /// e.g. `[IF NOT EXISTS] tbl_name`
  #[inline]
  pub fn parse_create_post_table(&mut self) {
    todo!("parse_create_post_table")
  }

  /// Parse the table body (column definitions, constraints, or `AS SELECT ...`),
  /// e.g. `(id INT PRIMARY KEY, name VARCHAR(255))`
  #[inline]
  pub fn parse_create_table_body(&mut self) {
    todo!("parse_create_table_body")
  }
}
