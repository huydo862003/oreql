use crate::dialects::parse::DialectParser;
use crate::dialects::parse::context::ParserContext;

impl<D: DialectParser> ParserContext<'_, D> {
  #[inline]
  pub fn parse_begin(&mut self) {
    todo!("parse_begin")
  }

  #[inline]
  pub fn parse_commit(&mut self) {
    todo!("parse_commit")
  }

  #[inline]
  pub fn parse_rollback(&mut self) {
    todo!("parse_rollback")
  }
}
