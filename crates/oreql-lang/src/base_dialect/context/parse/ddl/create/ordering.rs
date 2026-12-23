use crate::OreqlSyntaxKind::*;
use crate::base_dialect::{DialectParser, ParserContext};

impl ParserContext<'_> {
  /// [Backbone] Parse `CREATE ORDERING FOR type_name { EQUALS ONLY | ORDER FULL } BY { RELATIVE | MAP | STATE } WITH func`
  ///
  /// ISO SQL DDL: user-defined type ordering specification
  #[inline]
  pub fn parse_create_ordering<D: DialectParser>(&mut self) {
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // CREATE
    self.eat_next_significant_token::<D>(); // ORDERING
    self.eat_if::<D>(KeywordFor);
    D::parse_name_reference(self);
    // EQUALS ONLY | ORDER FULL
    if self
      .next_significant_kind::<D>()
      .is_can_be_identifier_group()
    {
      self.eat_next_significant_token::<D>(); // EQUALS | ORDER
      if self
        .next_significant_kind::<D>()
        .is_can_be_identifier_group()
      {
        self.eat_next_significant_token::<D>(); // ONLY | FULL
      }
    }
    // BY { RELATIVE | MAP | STATE } WITH func
    if self.next_significant_kind::<D>() == KeywordBy {
      self.eat_next_significant_token::<D>(); // BY
      if self
        .next_significant_kind::<D>()
        .is_can_be_identifier_group()
      {
        self.eat_next_significant_token::<D>(); // RELATIVE | MAP | STATE
      }
      if self.next_significant_kind::<D>() == KeywordWith {
        self.eat_next_significant_token::<D>(); // WITH
        D::parse_name_reference(self);
      }
    }
    self.builder.finish_node(CreateOrderingStatement);
  }

  /// [Backbone] Parse `ORDERING FOR type_name [CASCADE | RESTRICT]`
  ///
  /// Called after DROP was consumed by `parse_drop`, closes that outer node
  #[inline]
  pub fn parse_drop_ordering<D: DialectParser>(&mut self) {
    self.eat_next_significant_token::<D>(); // ORDERING
    self.eat_if::<D>(KeywordFor);
    if self.next_significant_kind::<D>() == KeywordIf {
      self.parse_if_exists_clause::<D>();
    }
    D::parse_name_reference(self);
    if matches!(
      self.next_significant_kind::<D>(),
      KeywordCascade | KeywordRestrict
    ) {
      self.parse_drop_behavior_clause::<D>();
    }
    self.builder.finish_node(DropOrderingStatement);
  }

  /// [Backbone] Parse `CREATE [OR REPLACE] TRANSFORM FOR type_name lang_name ( FROM SQL WITH FUNCTION f [, TO SQL WITH FUNCTION f] )`
  ///
  /// ISO SQL DDL: external language type transform definitions
  #[inline]
  pub fn parse_create_transform<D: DialectParser>(&mut self) {
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // CREATE
    if self.next_significant_kind::<D>() == KeywordOr {
      self.eat_next_significant_token::<D>(); // OR
      self.eat_next_significant_token::<D>(); // REPLACE
    }
    self.eat_next_significant_token::<D>(); // TRANSFORM
    self.eat_if::<D>(KeywordFor);
    D::parse_name_reference(self);
    // language name (identifier)
    if self
      .next_significant_kind::<D>()
      .is_can_be_identifier_group()
    {
      self.eat_next_significant_token::<D>(); // lang name
    }
    // ( FROM SQL WITH FUNCTION f [, TO SQL WITH FUNCTION f] )
    if self.eat_if::<D>(LParen) {
      loop {
        // FROM SQL or TO SQL
        let kind = self.next_significant_kind::<D>();
        if kind == KeywordFrom || kind == KeywordTo {
          self.eat_next_significant_token::<D>(); // FROM | TO
          // SQL (bare identifier)
          if self
            .next_significant_kind::<D>()
            .is_can_be_identifier_group()
          {
            self.eat_next_significant_token::<D>(); // SQL
          }
          if self.next_significant_kind::<D>() == KeywordWith {
            self.eat_next_significant_token::<D>(); // WITH
            self.eat_if::<D>(KeywordFunction);
            D::parse_name_reference(self);
          }
        } else {
          break;
        }
        if !self.eat_if::<D>(Comma) {
          break;
        }
      }
      self.eat_if::<D>(RParen);
    }
    self.builder.finish_node(CreateTransformStatement);
  }

  /// [Backbone] Parse `TRANSFORM { ALL | FOR LANGUAGE lang } FOR type_name`
  ///
  /// Called after DROP was consumed by `parse_drop`, closes that outer node
  #[inline]
  pub fn parse_drop_transform<D: DialectParser>(&mut self) {
    self.eat_next_significant_token::<D>(); // TRANSFORM
    if self.next_significant_kind::<D>() == KeywordAll {
      self.eat_next_significant_token::<D>(); // ALL
    } else if self.next_significant_kind::<D>() == KeywordFor {
      self.eat_next_significant_token::<D>(); // FOR
      // LANGUAGE lang_name
      if self.next_significant_kind::<D>() == KeywordLanguage {
        self.eat_next_significant_token::<D>(); // LANGUAGE
        // lang name (usually an identifier or a keyword like SQL)
        if self.next_significant_kind::<D>() != KeywordFor {
          self.eat_next_significant_token::<D>(); // lang name
        }
      }
    }
    self.eat_if::<D>(KeywordFor);
    D::parse_name_reference(self);
    self.builder.finish_node(DropTransformStatement);
  }

  /// [Backbone] Parse `CREATE TRANSLATION name FOR src TO tgt FROM base`
  ///
  /// ISO SQL DDL: character set translation definitions
  #[inline]
  pub fn parse_create_translation<D: DialectParser>(&mut self) {
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // CREATE
    self.eat_next_significant_token::<D>(); // TRANSLATION
    D::parse_name_reference(self);
    // FOR src_charset TO tgt_charset
    if self.next_significant_kind::<D>() == KeywordFor {
      self.eat_next_significant_token::<D>(); // FOR
      D::parse_name_reference(self);
    }
    if self.next_significant_kind::<D>() == KeywordTo {
      self.eat_next_significant_token::<D>(); // TO
      D::parse_name_reference(self);
    }
    // FROM existing_translation | IDENTITY
    if self.next_significant_kind::<D>() == KeywordFrom {
      self.eat_next_significant_token::<D>(); // FROM
      D::parse_name_reference(self);
    }
    self.builder.finish_node(CreateTranslationStatement);
  }

  /// [Backbone] Parse `TRANSLATION name [CASCADE | RESTRICT]`
  ///
  /// Called after DROP was consumed by `parse_drop`, closes that outer node
  #[inline]
  pub fn parse_drop_translation<D: DialectParser>(&mut self) {
    self.eat_next_significant_token::<D>(); // TRANSLATION
    if self.next_significant_kind::<D>() == KeywordIf {
      self.parse_if_exists_clause::<D>();
    }
    D::parse_name_reference(self);
    if matches!(
      self.next_significant_kind::<D>(),
      KeywordCascade | KeywordRestrict
    ) {
      self.parse_drop_behavior_clause::<D>();
    }
    self.builder.finish_node(DropTranslationStatement);
  }
}
