use crate::dialects::parse::DialectParser;
use crate::dialects::parse::context::ParserContext;

impl<D: DialectParser> ParserContext<'_, D> {
  #[inline]
  pub fn parse_merge(&mut self) {
    todo!("parse_merge")
  }
}
