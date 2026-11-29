use crate::dialects::parse::DialectParser;
use crate::dialects::parse::TokenizeConfig;
use crate::dialects::parse::context::ParserContext;

impl<D: DialectParser> ParserContext<'_, D> {
  pub(crate) fn parse_select(&mut self, _tokenize_config: &TokenizeConfig) {
    todo!("parse_select")
  }
}
