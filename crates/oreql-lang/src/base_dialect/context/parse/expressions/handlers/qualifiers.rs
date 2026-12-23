//! Handlers for postfix qualified expressions (FILTER, OVER, WITHIN GROUP, etc.)

use crate::base_dialect::DialectParser;
use crate::base_dialect::context::ParserContext;
use crate::base_dialect::context::parse::expressions::ExpressionConfig;
use crate::{OreqlDiagnosticKind, OreqlSyntaxKind};

impl ParserContext<'_> {
  /// [Dispatch handler] Parse `expr FILTER (WHERE condition)`
  #[inline]
  pub fn parse_filter_expression<D: DialectParser>(&mut self, _config: &ExpressionConfig) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordFilter));
    self.eat_next_significant_token::<D>(); // FILTER
    self.expect::<D>(
      OreqlSyntaxKind::LParen,
      OreqlDiagnosticKind::ExpectedToken { expected: "(" },
    );
    self.expect::<D>(
      OreqlSyntaxKind::KeywordWhere,
      OreqlDiagnosticKind::ExpectedToken { expected: "WHERE" },
    );
    D::parse_expression(self);
    self.expect::<D>(
      OreqlSyntaxKind::RParen,
      OreqlDiagnosticKind::ExpectedToken { expected: ")" },
    );
    self.builder.finish_node(OreqlSyntaxKind::FilterExpression);
  }

  /// [Dispatch handler] Parse `expr OVER (window_spec)` or `expr OVER window_name`
  #[inline]
  pub fn parse_over_expression<D: DialectParser>(&mut self, _config: &ExpressionConfig) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordOver));
    self.eat_next_significant_token::<D>(); // OVER
    if self.is_at_significant_kind::<D>(OreqlSyntaxKind::LParen) {
      D::parse_window_specification(self);
    } else {
      // Named window reference: OVER window_name
      D::parse_identifier(self);
    }
    self
      .builder
      .finish_node(OreqlSyntaxKind::WindowCallExpression);
  }

  /// [Dispatch handler] Parse `expr WITHIN GROUP (ORDER BY ...)`
  #[inline]
  pub fn parse_within_group_expression<D: DialectParser>(&mut self, _config: &ExpressionConfig) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordWithinGroup));
    self.eat_next_significant_token::<D>(); // WITHIN GROUP
    self.expect::<D>(
      OreqlSyntaxKind::LParen,
      OreqlDiagnosticKind::ExpectedToken { expected: "(" },
    );
    // WITHIN GROUP requires ORDER BY
    if self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordOrderBy) {
      D::parse_order_by_clause(self);
    } else {
      self.expect::<D>(
        OreqlSyntaxKind::KeywordOrderBy,
        OreqlDiagnosticKind::ExpectedToken {
          expected: "ORDER BY",
        },
      );
    }
    self.expect::<D>(
      OreqlSyntaxKind::RParen,
      OreqlDiagnosticKind::ExpectedToken { expected: ")" },
    );
    self
      .builder
      .finish_node(OreqlSyntaxKind::WithinGroupExpression);
  }

  /// [Dispatch handler] Parse `expr FORMAT JSON`
  #[inline]
  pub fn parse_format_expression<D: DialectParser>(&mut self, _config: &ExpressionConfig) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordFormat));
    self.eat_next_significant_token::<D>(); // FORMAT
    D::parse_identifier(self); // JSON or other format name
    self.builder.finish_node(OreqlSyntaxKind::FormatExpression);
  }

  /// [Dispatch handler] Parse `expr AT TIME ZONE 'zone'`
  #[inline]
  pub fn parse_at_time_zone_expression<D: DialectParser>(&mut self, config: &ExpressionConfig) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordAt));
    self.eat_next_significant_token::<D>(); // AT
    self.eat_next_significant_token::<D>(); // TIME
    self.eat_next_significant_token::<D>(); // ZONE
    // Wrap the timezone value in TimeZoneSpecification so it's structurally explicit
    self.builder.start_node();
    self.parse_expression_binding_power::<D>(
      config,
      crate::base_dialect::prec::POSTFIX + 1,
    );
    self
      .builder
      .finish_node(OreqlSyntaxKind::TimeZoneSpecification);
    self
      .builder
      .finish_node(OreqlSyntaxKind::AtTimeZoneExpression);
  }

  /// [Dispatch handler] Parse a postfix keyword-only expression (e.g `IGNORE NULLS`, `RESPECT NULLS`)
  #[inline]
  pub fn parse_postfix_keyword_expression<D: DialectParser>(&mut self, _config: &ExpressionConfig) {
    debug_assert!(matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::KeywordIgnore | OreqlSyntaxKind::KeywordRespect
    ));
    self.builder.start_node(); // Operator
    // Eat all matched keyword tokens (e.g IGNORE NULLS, RESPECT NULLS)
    while matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::KeywordIgnore
        | OreqlSyntaxKind::KeywordRespect
        | OreqlSyntaxKind::KeywordNulls
    ) {
      self.eat_next_significant_token::<D>();
    }
    self.builder.finish_node(OreqlSyntaxKind::Operator);
    self.builder.finish_node(OreqlSyntaxKind::UnaryExpression);
  }
}
