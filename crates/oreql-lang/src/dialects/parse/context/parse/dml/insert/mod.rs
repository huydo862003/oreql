use crate::dialects::parse::DialectParser;
use crate::dialects::parse::context::ParserContext;

impl<D: DialectParser> ParserContext<'_, D> {
  #[inline]
  pub fn parse_insert(&mut self) {
    todo!("parse_insert")
  }
}
