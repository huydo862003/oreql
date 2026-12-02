//! Handlers for postfix qualified expressions (FILTER, OVER, WITHIN GROUP, etc.)

use crate::OreqlDiagnosticKind;
use crate::OreqlSyntaxKind;
use crate::dialects::parse::DialectParser;
use crate::dialects::parse::configs::ExpressionConfig;
use crate::dialects::parse::context::ParserContext;

impl ParserContext<'_> {
  /// [Dispatch handler] Parse `expr FILTER (WHERE condition)`
  pub fn parse_filter_expression<D: DialectParser>(&mut self, config: &ExpressionConfig) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordFilter));
    self.eat_next_significant_token::<D>(); // FILTER
    self.expect::<D>(
      OreqlSyntaxKind::LParen,
      OreqlDiagnosticKind::ExpectedToken { expected: "(" },
    );
    self.eat_if::<D>(OreqlSyntaxKind::KeywordWhere);
    self.parse_expression_binding_power::<D>(config, 0);
    self.expect::<D>(
      OreqlSyntaxKind::RParen,
      OreqlDiagnosticKind::ExpectedToken { expected: ")" },
    );
    self.builder.finish_node(OreqlSyntaxKind::FilterExpression);
  }

  /// [Dispatch handler] Parse `expr OVER (window_spec)` or `expr OVER window_name`
  pub fn parse_over_expression<D: DialectParser>(&mut self, config: &ExpressionConfig) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordOver));
    self.eat_next_significant_token::<D>(); // OVER
    if self.is_at_significant_kind::<D>(OreqlSyntaxKind::LParen) {
      // Window specification: OVER (PARTITION BY ... ORDER BY ... ROWS/RANGE ...)
      self.eat_next_significant_token::<D>(); // (
      // For now, parse inner content as comma-separated expressions
      // TODO: proper window specification parsing (PARTITION BY, ORDER BY, frame)
      while !self.is_at_significant_kind::<D>(OreqlSyntaxKind::RParen)
        && !self.is_at_significant_kind::<D>(OreqlSyntaxKind::Eof)
      {
        self.parse_expression_binding_power::<D>(config, 0);
        if !self.eat_if::<D>(OreqlSyntaxKind::Comma) {
          break;
        }
      }
      self.expect::<D>(
        OreqlSyntaxKind::RParen,
        OreqlDiagnosticKind::ExpectedToken { expected: ")" },
      );
    } else {
      // Named window reference: OVER window_name
      D::parse_identifier(self);
    }
    self
      .builder
      .finish_node(OreqlSyntaxKind::WindowFunctionCall);
  }

  /// [Dispatch handler] Parse `expr WITHIN GROUP (ORDER BY ...)`
  pub fn parse_within_group_expression<D: DialectParser>(&mut self, config: &ExpressionConfig) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordWithin));
    self.eat_next_significant_token::<D>(); // WITHIN
    // GROUP is tokenized as Identifier, eat it if present
    self.eat_if::<D>(OreqlSyntaxKind::Identifier);
    self.expect::<D>(
      OreqlSyntaxKind::LParen,
      OreqlDiagnosticKind::ExpectedToken { expected: "(" },
    );
    // Parse ORDER BY and remaining content as expressions for now
    while !self.is_at_significant_kind::<D>(OreqlSyntaxKind::RParen)
      && !self.is_at_significant_kind::<D>(OreqlSyntaxKind::Eof)
    {
      self.parse_expression_binding_power::<D>(config, 0);
      if !self.eat_if::<D>(OreqlSyntaxKind::Comma) {
        break;
      }
    }
    self.expect::<D>(
      OreqlSyntaxKind::RParen,
      OreqlDiagnosticKind::ExpectedToken { expected: ")" },
    );
    self
      .builder
      .finish_node(OreqlSyntaxKind::WithinGroupExpression);
  }

  /// [Dispatch handler] Parse a postfix keyword-only expression (e.g `IGNORE NULLS`, `RESPECT NULLS`)
  pub fn parse_postfix_keyword_expression<D: DialectParser>(&mut self, node_kind: OreqlSyntaxKind) {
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
    self.builder.finish_node(node_kind);
  }
}
