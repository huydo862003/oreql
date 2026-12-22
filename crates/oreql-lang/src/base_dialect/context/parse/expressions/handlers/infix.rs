//! Handlers for keyword infix expressions (BETWEEN, IN, LIKE, IS, etc.)

use crate::base_dialect::DialectParser;
use crate::base_dialect::context::ParserContext;
use crate::base_dialect::context::parse::expressions::ExpressionConfig;
use crate::{OreqlDiagnosticKind, OreqlSyntaxKind};

impl ParserContext<'_> {
  /// [Dispatch handler] Parse `operand.member` member access
  pub fn parse_dot_expression<D: DialectParser>(&mut self, _config: &ExpressionConfig) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::Dot));
    self.eat_next_significant_token::<D>(); // .
    // Right side: identifier or star (for qualified star `t.*`)
    if self.is_at_significant_kind::<D>(OreqlSyntaxKind::Star) {
      self.eat_next_significant_token::<D>();
      self
        .builder
        .finish_node(OreqlSyntaxKind::QualifiedStarExpression);
    } else {
      D::parse_identifier(self);
      self.builder.finish_node(OreqlSyntaxKind::DotExpression);
    }
  }

  /// [Dispatch handler] Parse `operand [NOT] BETWEEN low AND high`
  pub fn parse_between_expression<D: DialectParser>(&mut self, config: &ExpressionConfig) {
    self.eat_if::<D>(OreqlSyntaxKind::KeywordNot);
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordBetween));
    self.eat_next_significant_token::<D>(); // BETWEEN
    // BETWEEN SYMMETRIC - ISO SQL T461 symmetric range predicate
    self.eat_if::<D>(OreqlSyntaxKind::KeywordSymmetric);
    // Parse low bound at higher precedence to avoid binding AND as boolean
    self.parse_expression_binding_power::<D>(config, 51);
    self.expect::<D>(
      OreqlSyntaxKind::KeywordAnd,
      OreqlDiagnosticKind::ExpectedToken { expected: "AND" },
    );
    // Parse high bound at same precedence
    self.parse_expression_binding_power::<D>(config, 51);
    self.builder.finish_node(OreqlSyntaxKind::BetweenExpression);
  }

  /// [Dispatch handler] Parse `operand [NOT] IN (expr1, expr2, ...)` or `operand [NOT] IN (SELECT ...)`
  pub fn parse_in_expression<D: DialectParser>(&mut self, _config: &ExpressionConfig) {
    self.eat_if::<D>(OreqlSyntaxKind::KeywordNot);
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordIn));
    self.eat_next_significant_token::<D>(); // IN
    self.expect::<D>(
      OreqlSyntaxKind::LParen,
      OreqlDiagnosticKind::ExpectedToken { expected: "(" },
    );
    // Check for subquery: IN (SELECT ...), IN (WITH ...), or IN (VALUES ...)
    if matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::KeywordSelect
        | OreqlSyntaxKind::KeywordWith
        | OreqlSyntaxKind::KeywordValues
    ) {
      self.builder.start_node();
      D::parse_dml_query_statement(self);
      self
        .builder
        .finish_node(OreqlSyntaxKind::SubqueryExpression);
    } else if !self.is_at_significant_kind::<D>(OreqlSyntaxKind::RParen) {
      D::parse_expression(self);
      // Optional AS alias after each IN-list value (Oracle/Snowflake PIVOT style)
      if self.eat_if::<D>(OreqlSyntaxKind::KeywordAs) {
        D::parse_identifier(self);
      }
      while self.eat_if::<D>(OreqlSyntaxKind::Comma) {
        D::parse_expression(self);
        if self.eat_if::<D>(OreqlSyntaxKind::KeywordAs) {
          D::parse_identifier(self);
        }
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
    self.parse_pattern_with_escape::<D>(config, OreqlSyntaxKind::LikeExpression);
  }

  /// [Dispatch handler] Parse `operand [NOT] ILIKE pattern [ESCAPE char]`
  pub fn parse_ilike_expression<D: DialectParser>(&mut self, config: &ExpressionConfig) {
    self.parse_pattern_with_escape::<D>(config, OreqlSyntaxKind::IlikeExpression);
  }

  /// [Dispatch handler] Parse `operand [NOT] RLIKE pattern`
  pub fn parse_rlike_expression<D: DialectParser>(&mut self, config: &ExpressionConfig) {
    self.parse_pattern_no_escape::<D>(config, OreqlSyntaxKind::RlikeExpression);
  }

  /// [Dispatch handler] Parse `operand [NOT] SIMILAR TO pattern [ESCAPE char]`
  pub fn parse_similar_to_expression<D: DialectParser>(&mut self, config: &ExpressionConfig) {
    self.parse_pattern_with_escape::<D>(
      config,
      OreqlSyntaxKind::SimilarToExpression,
    );
  }

  /// [Dispatch handler] Parse `operand [NOT] GLOB pattern`
  pub fn parse_glob_expression<D: DialectParser>(&mut self, config: &ExpressionConfig) {
    self.parse_pattern_no_escape::<D>(config, OreqlSyntaxKind::GlobExpression);
  }

  /// Parse LIKE-family pattern with optional ESCAPE
  fn parse_pattern_with_escape<D: DialectParser>(
    &mut self,
    config: &ExpressionConfig,
    node_kind: OreqlSyntaxKind,
  ) {
    self.parse_pattern_core::<D>(config);
    if self.eat_if::<D>(OreqlSyntaxKind::KeywordEscape) {
      self.parse_expression_binding_power::<D>(config, 51);
    }
    self.builder.finish_node(node_kind);
  }

  /// Parse LIKE-family pattern without ESCAPE
  fn parse_pattern_no_escape<D: DialectParser>(
    &mut self,
    config: &ExpressionConfig,
    node_kind: OreqlSyntaxKind,
  ) {
    self.parse_pattern_core::<D>(config);
    self.builder.finish_node(node_kind);
  }

  /// Core pattern parsing: eat [NOT] keyword pattern
  fn parse_pattern_core<D: DialectParser>(&mut self, config: &ExpressionConfig) {
    self.eat_if::<D>(OreqlSyntaxKind::KeywordNot);
    debug_assert!(matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::KeywordLike
        | OreqlSyntaxKind::KeywordIlike
        | OreqlSyntaxKind::KeywordRlike
        | OreqlSyntaxKind::KeywordSimilarTo
        | OreqlSyntaxKind::KeywordGlob
        | OreqlSyntaxKind::KeywordRegexp
        | OreqlSyntaxKind::KeywordDTilde
        | OreqlSyntaxKind::KeywordDTildeStar
        | OreqlSyntaxKind::KeywordTTilde
    ));
    self.eat_next_significant_token::<D>();
    self.eat_if::<D>(OreqlSyntaxKind::KeywordTo); // SIMILAR TO
    self.parse_expression_binding_power::<D>(config, 51);
  }

  /// [Dispatch handler] Parse `operand IS [NOT] NULL | TRUE | FALSE | DISTINCT FROM expr | JSON ...`
  pub fn parse_is_expression<D: DialectParser>(&mut self, config: &ExpressionConfig) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordIs));
    self.eat_next_significant_token::<D>(); // IS
    let negated = self.eat_if::<D>(OreqlSyntaxKind::KeywordNot);
    // IS [NOT] JSON [VALUE|ARRAY|OBJECT|SCALAR] [WITH UNIQUE KEYS] (SQL:2023 T821-T826)
    if self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordJson) {
      self.eat_next_significant_token::<D>(); // JSON
      // Optional type qualifier: VALUE, ARRAY, OBJECT, SCALAR
      match self.next_significant_kind::<D>() {
        OreqlSyntaxKind::KeywordValue
        | OreqlSyntaxKind::KeywordArray
        | OreqlSyntaxKind::KeywordObject
        | OreqlSyntaxKind::KeywordScalar => {
          self.eat_next_significant_token::<D>();
        }
        OreqlSyntaxKind::KeywordUnique => {
          // IS JSON UNIQUE KEYS (without WITH): bare form
          self.eat_next_significant_token::<D>(); // UNIQUE
          self.eat_if::<D>(OreqlSyntaxKind::KeywordKeys);
          self.builder.finish_node(OreqlSyntaxKind::IsJsonExpression);
          return;
        }
        _ => {}
      }
      // Optional WITH UNIQUE KEYS after type qualifier (SQL:2023 T826)
      if self.eat_if::<D>(OreqlSyntaxKind::KeywordWith) {
        self.eat_if::<D>(OreqlSyntaxKind::KeywordUnique);
        self.eat_if::<D>(OreqlSyntaxKind::KeywordKeys);
      }
      self.builder.finish_node(OreqlSyntaxKind::IsJsonExpression);
      return;
    }
    let _ = negated;
    // IS [NOT] DISTINCT FROM expr
    if self.eat_if::<D>(OreqlSyntaxKind::KeywordDistinct) {
      self.expect::<D>(
        OreqlSyntaxKind::KeywordFrom,
        OreqlDiagnosticKind::ExpectedToken { expected: "FROM" },
      );
      self.parse_expression_binding_power::<D>(config, 51);
    } else {
      // IS [NOT] NULL | TRUE | FALSE | UNKNOWN
      self.parse_expression_binding_power::<D>(config, 51);
    }
    self.builder.finish_node(OreqlSyntaxKind::IsExpression);
  }

  /// [Dispatch handler] Parse `operand :: type` or `operand .: type`
  pub fn parse_type_cast_expression<D: DialectParser>(&mut self, _config: &ExpressionConfig) {
    debug_assert!(matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::DColon | OreqlSyntaxKind::DotColon
    ));
    self.eat_next_significant_token::<D>(); // :: or .:
    D::parse_data_type(self);
    self
      .builder
      .finish_node(OreqlSyntaxKind::TypeCastExpression);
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
