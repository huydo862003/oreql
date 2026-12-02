//! Handlers for keyword infix expressions (BETWEEN, IN, LIKE, IS, etc.)

use crate::dialects::parse::DialectParser;
use crate::dialects::parse::configs::ExpressionConfig;
use crate::dialects::parse::context::ParserContext;
use crate::{OreqlDiagnosticKind, OreqlSyntaxKind};

impl ParserContext<'_> {
  /// [Dispatch handler] Parse `operand [NOT] BETWEEN low AND high`
  pub fn parse_between_expression<D: DialectParser>(&mut self, config: &ExpressionConfig) {
    self.eat_if::<D>(OreqlSyntaxKind::KeywordNot);
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordBetween));
    self.eat_next_significant_token::<D>(); // BETWEEN
    // Parse low bound at higher precedence to avoid binding AND as boolean
    self.parse_expression_binding_power::<D>(config, 51);
    self.eat_if::<D>(OreqlSyntaxKind::KeywordAnd);
    // Parse high bound at same precedence
    self.parse_expression_binding_power::<D>(config, 51);
    self.builder.finish_node(OreqlSyntaxKind::BetweenExpression);
  }

  /// [Dispatch handler] Parse `operand [NOT] IN (expr1, expr2, ...)`
  pub fn parse_in_expression<D: DialectParser>(&mut self, config: &ExpressionConfig) {
    self.eat_if::<D>(OreqlSyntaxKind::KeywordNot);
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordIn));
    self.eat_next_significant_token::<D>(); // IN
    self.expect::<D>(
      OreqlSyntaxKind::LParen,
      OreqlDiagnosticKind::ExpectedToken { expected: "(" },
    );
    if !self.is_at_significant_kind::<D>(OreqlSyntaxKind::RParen) {
      self.parse_expression_binding_power::<D>(config, 0);
      while self.eat_if::<D>(OreqlSyntaxKind::Comma) {
        self.parse_expression_binding_power::<D>(config, 0);
      }
    }
    self.expect::<D>(
      OreqlSyntaxKind::RParen,
      OreqlDiagnosticKind::ExpectedToken { expected: ")" },
    );
    self.builder.finish_node(OreqlSyntaxKind::InExpression);
  }

  /// [Dispatch handler] Parse `operand [NOT] LIKE pattern [ESCAPE char]`
  pub fn parse_like_expression<D: DialectParser>(&mut self, config: &ExpressionConfig) {
    self.parse_pattern_expression::<D>(config, OreqlSyntaxKind::LikeExpression, true);
  }

  /// [Dispatch handler] Parse `operand [NOT] ILIKE pattern [ESCAPE char]`
  pub fn parse_ilike_expression<D: DialectParser>(&mut self, config: &ExpressionConfig) {
    self.parse_pattern_expression::<D>(config, OreqlSyntaxKind::IlikeExpression, true);
  }

  /// [Dispatch handler] Parse `operand [NOT] RLIKE pattern`
  pub fn parse_rlike_expression<D: DialectParser>(&mut self, config: &ExpressionConfig) {
    self.parse_pattern_expression::<D>(config, OreqlSyntaxKind::RlikeExpression, false);
  }

  /// [Dispatch handler] Parse `operand [NOT] SIMILAR TO pattern [ESCAPE char]`
  pub fn parse_similar_to_expression<D: DialectParser>(&mut self, config: &ExpressionConfig) {
    self.parse_pattern_expression::<D>(config, OreqlSyntaxKind::SimilarToExpression, true);
  }

  /// [Dispatch handler] Parse `operand [NOT] GLOB pattern`
  pub fn parse_glob_expression<D: DialectParser>(&mut self, config: &ExpressionConfig) {
    self.parse_pattern_expression::<D>(config, OreqlSyntaxKind::GlobExpression, false);
  }

  /// Shared helper for LIKE-family expressions
  fn parse_pattern_expression<D: DialectParser>(
    &mut self,
    config: &ExpressionConfig,
    node_kind: OreqlSyntaxKind,
    supports_escape: bool,
  ) {
    self.eat_if::<D>(OreqlSyntaxKind::KeywordNot);
    // Eat keyword(s): LIKE, ILIKE, RLIKE, GLOB, or SIMILAR TO
    self.eat_next_significant_token::<D>();
    if self.eat_if::<D>(OreqlSyntaxKind::KeywordTo) {
      // SIMILAR TO
    }
    self.parse_expression_binding_power::<D>(config, 51);
    if supports_escape && self.eat_if::<D>(OreqlSyntaxKind::KeywordEscape) {
      self.parse_expression_binding_power::<D>(config, 51);
    }
    self.builder.finish_node(node_kind);
  }

  /// [Dispatch handler] Parse `operand IS [NOT] NULL | TRUE | FALSE | DISTINCT FROM expr`
  pub fn parse_is_expression<D: DialectParser>(&mut self, config: &ExpressionConfig) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordIs));
    self.eat_next_significant_token::<D>(); // IS
    self.eat_if::<D>(OreqlSyntaxKind::KeywordNot);
    // IS [NOT] DISTINCT FROM expr
    if self.eat_if::<D>(OreqlSyntaxKind::KeywordDistinct) {
      self.eat_if::<D>(OreqlSyntaxKind::KeywordFrom);
      self.parse_expression_binding_power::<D>(config, 51);
    } else {
      // IS [NOT] NULL | TRUE | FALSE | UNKNOWN
      self.parse_expression_binding_power::<D>(config, 51);
    }
    self.builder.finish_node(OreqlSyntaxKind::IsExpression);
  }

  /// [Dispatch handler] Parse `operand OVERLAPS operand`
  pub fn parse_overlaps_expression<D: DialectParser>(&mut self, config: &ExpressionConfig) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordOverlaps));
    self.eat_next_significant_token::<D>(); // OVERLAPS
    self.parse_expression_binding_power::<D>(config, 51);
    self
      .builder
      .finish_node(OreqlSyntaxKind::OverlapsExpression);
  }
}
