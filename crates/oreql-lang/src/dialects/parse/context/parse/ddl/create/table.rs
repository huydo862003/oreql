use crate::dialects::parse::DialectParser;
use crate::dialects::parse::context::ParserContext;

impl<D: DialectParser> ParserContext<'_, D> {
  #[inline]
  pub(super) fn parse_create_table(&mut self) {
    self.parse_create_pre_table();
    self.parse_create_post_table();
    self.parse_table_body();
  }

  #[inline]
  fn parse_create_pre_table(&mut self) {
    todo!("parse_create_pre_table")
  }

  #[inline]
  fn parse_create_post_table(&mut self) {
    todo!("parse_create_post_table")
  }

  #[inline]
  fn parse_table_body(&mut self) {
    todo!("parse_table_body")
  }
}
