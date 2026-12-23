use crate::OreqlSyntaxKind;
use crate::base_dialect::DialectParser;
use crate::base_dialect::context::ParserContext;

impl ParserContext<'_> {
  /// Parse a JSONPath expression: `$.store.book[0].*`
  pub fn parse_json_path<D: DialectParser>(&mut self) {
    self.builder.start_node(); // JsonPathExpression

    let (kind, _) = self.eat_next_significant_json_path_token::<D>();
    if kind == OreqlSyntaxKind::Dollar {
      self.builder.start_node();
      self.builder.finish_node(OreqlSyntaxKind::JsonPathRoot);
    }

    loop {
      let peek = self.peek_next_significant_json_path_token::<D>();
      match peek.kind {
        OreqlSyntaxKind::Eof => break,
        OreqlSyntaxKind::Dot => {
          let next = self.peek_nth_json_path_token::<D>(1);
          if next.kind == OreqlSyntaxKind::Dot {
            // .. recursive descent
            self.builder.start_node();
            self.eat_next_json_path_token::<D>(); // .
            self.eat_next_json_path_token::<D>(); // .
            let after = self.peek_next_significant_json_path_token::<D>().kind;
            if after == OreqlSyntaxKind::Star {
              self.eat_next_significant_json_path_token::<D>();
              self.builder.finish_node(OreqlSyntaxKind::JsonPathWildcard);
            } else if after == OreqlSyntaxKind::Identifier {
              self.eat_next_significant_json_path_token::<D>();
              self.builder.finish_node(OreqlSyntaxKind::JsonPathRecursive);
            } else {
              self.builder.finish_node(OreqlSyntaxKind::JsonPathRecursive);
            }
          } else {
            // .key or .*
            self.builder.start_node();
            self.eat_next_significant_json_path_token::<D>(); // .
            let after = self.peek_next_significant_json_path_token::<D>().kind;
            if after == OreqlSyntaxKind::Star {
              self.eat_next_significant_json_path_token::<D>();
              self.builder.finish_node(OreqlSyntaxKind::JsonPathWildcard);
            } else if matches!(
              after,
              OreqlSyntaxKind::Identifier | OreqlSyntaxKind::String
            ) {
              self.eat_next_significant_json_path_token::<D>();
              self.builder.finish_node(OreqlSyntaxKind::JsonPathKey);
            } else {
              self.builder.finish_node(OreqlSyntaxKind::JsonPathKey);
            }
          }
        }
        OreqlSyntaxKind::LBracket => {
          self.builder.start_node(); // wrap entire [content] in a node
          self.eat_next_significant_json_path_token::<D>(); // [
          let inner = self.peek_next_significant_json_path_token::<D>().kind;
          if inner == OreqlSyntaxKind::Star {
            // [*]
            self.eat_next_significant_json_path_token::<D>();
            if self.peek_next_significant_json_path_token::<D>().kind == OreqlSyntaxKind::RBracket {
              self.eat_next_significant_json_path_token::<D>();
            }
            self.builder.finish_node(OreqlSyntaxKind::JsonPathWildcard);
          } else if inner == OreqlSyntaxKind::Question {
            // [?(expr)]
            self.eat_next_significant_json_path_token::<D>(); // ?
            // Consume everything until matching ]
            loop {
              let next_kind = self.peek_next_significant_json_path_token::<D>().kind;
              if matches!(
                next_kind,
                OreqlSyntaxKind::RBracket | OreqlSyntaxKind::Eof
              ) {
                break;
              }
              self.eat_next_significant_json_path_token::<D>();
            }
            if self.peek_next_significant_json_path_token::<D>().kind == OreqlSyntaxKind::RBracket {
              self.eat_next_significant_json_path_token::<D>();
            }
            self.builder.finish_node(OreqlSyntaxKind::JsonPathFilter);
          } else if matches!(
            inner,
            OreqlSyntaxKind::Number | OreqlSyntaxKind::String
          ) {
            // [0], [0:5], or ['key']
            self.eat_next_significant_json_path_token::<D>();
            let after = self.peek_next_significant_json_path_token::<D>().kind;
            if after == OreqlSyntaxKind::Colon {
              self.eat_next_significant_json_path_token::<D>(); // :
              let end_kind = self.peek_next_significant_json_path_token::<D>().kind;
              if end_kind == OreqlSyntaxKind::Number {
                self.eat_next_significant_json_path_token::<D>();
              }
              if self.peek_next_significant_json_path_token::<D>().kind == OreqlSyntaxKind::RBracket
              {
                self.eat_next_significant_json_path_token::<D>();
              }
              self.builder.finish_node(OreqlSyntaxKind::JsonPathSlice);
            } else {
              if self.peek_next_significant_json_path_token::<D>().kind == OreqlSyntaxKind::RBracket
              {
                self.eat_next_significant_json_path_token::<D>();
              }
              self.builder.finish_node(OreqlSyntaxKind::JsonPathSubscript);
            }
          } else {
            // Unknown bracket content - consume until ]
            loop {
              let next_kind = self.peek_next_significant_json_path_token::<D>().kind;
              if matches!(
                next_kind,
                OreqlSyntaxKind::RBracket | OreqlSyntaxKind::Eof
              ) {
                break;
              }
              self.eat_next_significant_json_path_token::<D>();
            }
            if self.peek_next_significant_json_path_token::<D>().kind == OreqlSyntaxKind::RBracket {
              self.eat_next_significant_json_path_token::<D>();
            }
            self.builder.finish_node(OreqlSyntaxKind::JsonPathSubscript);
          }
        }
        _ => break,
      }
    }

    self
      .builder
      .finish_node(OreqlSyntaxKind::JsonPathExpression);
  }
}
