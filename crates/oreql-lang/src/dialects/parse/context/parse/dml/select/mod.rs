use crate::dialects::parse::DialectParser;
use crate::dialects::parse::context::ParserContext;

impl<D: DialectParser> ParserContext<'_, D> {
  #[inline]
  pub fn parse_select(&mut self) {
    todo!("parse_select")
  }
}
