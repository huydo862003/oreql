use crate::OreqlSyntaxKind::*;
use crate::dialects::parse::DialectParser;
use crate::dialects::parse::TokenizeConfig;
use crate::dialects::parse::context::ParserContext;

impl<D: DialectParser> ParserContext<'_, D> {
  /// Parse a single SQL statement based on its leading keyword.
  pub(crate) fn parse_statement(&mut self, tokenize_config: &TokenizeConfig) {
    let kind = self.peek_next_significant_token(tokenize_config).kind;
    match kind {
      KeywordSelect => self.parse_select(tokenize_config),
      KeywordInsert => self.parse_insert(tokenize_config),
      KeywordUpdate => self.parse_update(tokenize_config),
      KeywordDelete => self.parse_delete(tokenize_config),
      KeywordCreate => self.parse_create(tokenize_config),
      _ => todo!("parse_statement: {kind:?}"),
    }
  }

  fn parse_select(&mut self, _tokenize_config: &TokenizeConfig) {
    todo!("parse_select")
  }

  fn parse_insert(&mut self, _tokenize_config: &TokenizeConfig) {
    todo!("parse_insert")
  }

  fn parse_update(&mut self, _tokenize_config: &TokenizeConfig) {
    todo!("parse_update")
  }

  fn parse_delete(&mut self, _tokenize_config: &TokenizeConfig) {
    todo!("parse_delete")
  }
}
