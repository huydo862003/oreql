use crate::OreqlSyntaxKind::*;
use crate::base_dialect::{DialectParser, ParserContext};

impl ParserContext<'_> {
  /// [Backbone] Parse `CREATE CAST (src AS tgt) WITH FUNCTION f | WITH INOUT | WITHOUT FUNCTION [AS ASSIGNMENT | AS IMPLICIT]`
  ///
  /// ISO SQL DDL: user-defined type cast definitions
  #[inline]
  pub fn parse_create_cast<D: DialectParser>(&mut self) {
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // CREATE
    self.eat_next_significant_token::<D>(); // CAST
    if self.eat_if::<D>(LParen) {
      self.builder.start_node();
      D::parse_data_type(self);
      self.eat_if::<D>(KeywordAs);
      D::parse_data_type(self);
      self.builder.finish_node(CastTypeSignature);
      self.eat_if::<D>(RParen);
    }
    if self.next_significant_kind::<D>() == KeywordWith {
      self.eat_next_significant_token::<D>(); // WITH
      if self.next_significant_kind::<D>() == KeywordFunction {
        self.eat_next_significant_token::<D>(); // FUNCTION
        D::parse_name_reference(self);
        if self.next_significant_kind::<D>() == LParen {
          self.eat_next_significant_token::<D>(); // (
          if self.next_significant_kind::<D>() != RParen {
            D::parse_data_type(self);
            while self.eat_if::<D>(Comma) {
              D::parse_data_type(self);
            }
          }
          self.eat_if::<D>(RParen);
        }
      } else if self
        .next_significant_kind::<D>()
        .is_can_be_identifier_group()
      {
        // INOUT
        self.eat_next_significant_token::<D>();
      }
    } else if self.next_significant_kind::<D>() == KeywordWithout {
      self.eat_next_significant_token::<D>(); // WITHOUT
      self.eat_if::<D>(KeywordFunction);
    }
    // AS ASSIGNMENT | AS IMPLICIT
    if self.next_significant_kind::<D>() == KeywordAs {
      self.eat_next_significant_token::<D>(); // AS
      if self
        .next_significant_kind::<D>()
        .is_can_be_identifier_group()
      {
        self.eat_next_significant_token::<D>(); // ASSIGNMENT | IMPLICIT
      }
    }
    self.builder.finish_node(CreateCastStatement);
  }

  /// [Backbone] Parse `CAST (src AS tgt) [IF EXISTS] [CASCADE | RESTRICT]`
  ///
  /// Called after DROP was consumed by `parse_drop`, closes that outer node
  #[inline]
  pub fn parse_drop_cast<D: DialectParser>(&mut self) {
    self.eat_next_significant_token::<D>(); // CAST
    if self.next_significant_kind::<D>() == KeywordIf {
      self.parse_if_exists_clause::<D>();
    }
    if self.eat_if::<D>(LParen) {
      self.builder.start_node();
      D::parse_data_type(self);
      self.eat_if::<D>(KeywordAs);
      D::parse_data_type(self);
      self.builder.finish_node(CastTypeSignature);
      self.eat_if::<D>(RParen);
    }
    if matches!(
      self.next_significant_kind::<D>(),
      KeywordCascade | KeywordRestrict
    ) {
      self.parse_drop_behavior_clause::<D>();
    }
    self.builder.finish_node(DropCastStatement);
  }
}
