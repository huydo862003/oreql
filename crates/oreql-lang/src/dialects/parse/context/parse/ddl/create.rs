use crate::OreqlSyntaxKind::*;
use crate::dialects::parse::DialectParser;
use crate::dialects::parse::TokenizeConfig;
use crate::dialects::parse::context::ParserContext;

impl<D: DialectParser> ParserContext<'_, D> {
  /// Parse a `CREATE ...` statement by peeking ahead to identify the creatable object kind.
  pub(crate) fn parse_create(&mut self, tokenize_config: &TokenizeConfig) {
    let mut index = 0;
    loop {
      let kind = self.peek_nth_token(index, tokenize_config).kind;
      match kind {
        KeywordTable => return self.parse_create_table(tokenize_config),
        KeywordView => return self.parse_create_view(tokenize_config),
        KeywordIndex => return self.parse_create_index(tokenize_config),
        Eof => todo!("unexpected EOF in CREATE"),
        _ => index += 1,
      }
    }
  }

  fn parse_create_table(&mut self, tokenize_config: &TokenizeConfig) {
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

  fn parse_create_view(&mut self, _tokenize_config: &TokenizeConfig) {
    todo!("parse_create_view")
  }

  fn parse_create_index(&mut self, _tokenize_config: &TokenizeConfig) {
    todo!("parse_create_index")
  }
}
