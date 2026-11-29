mod table;

use crate::OreqlSyntaxKind::*;
use crate::dialects::parse::DialectParser;
use crate::dialects::parse::context::ParserContext;

impl<D: DialectParser> ParserContext<'_, D> {
  /// Parse a `CREATE ...` statement by peeking ahead to identify the creatable object kind.
  #[inline]
  pub fn parse_create(&mut self) {
    let mut index = 0;
    loop {
      let kind = D::peek_nth_token(self, index).kind;
      match kind {
        KeywordTable => return self.parse_create_table(),
        KeywordView => return self.parse_create_view(),
        KeywordIndex => return self.parse_create_index(),
        Eof => todo!("unexpected EOF in CREATE"),
        _ => index += 1,
      }
    }
  }

  #[inline]
  fn parse_create_view(&mut self) {
    todo!("parse_create_view")
  }

  #[inline]
  fn parse_create_index(&mut self) {
    todo!("parse_create_index")
  }
}
