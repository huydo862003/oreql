use crate::dialects::parse::DialectParser;
use crate::dialects::parse::TokenizeConfig;
use crate::dialects::parse::context::ParserContext;

impl<D: DialectParser> ParserContext<'_, D> {
  pub(super) fn parse_create_table(&mut self, tokenize_config: &TokenizeConfig) {
    self.parse_create_pre_table(tokenize_config);
    self.parse_create_post_table(tokenize_config);
    self.parse_table_body(tokenize_config);
  }

  fn parse_create_pre_table(&mut self, _tokenize_config: &TokenizeConfig) {
    todo!("parse_create_pre_table")
  }

  fn parse_create_post_table(&mut self, _tokenize_config: &TokenizeConfig) {
    todo!("parse_create_post_table")
  }

  fn parse_table_body(&mut self, _tokenize_config: &TokenizeConfig) {
    todo!("parse_table_body")
  }
}
