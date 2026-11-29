use crate::dialects::parse::DialectParser;
use crate::dialects::parse::context::ParserContext;

impl<D: DialectParser> ParserContext<'_, D> {
  #[inline]
  pub fn parse_truncate(&mut self) {
    todo!("parse_truncate")
  }
}
