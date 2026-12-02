//! Handlers for keyword-triggered atom expressions (CASE, CAST, EXISTS, etc.)

use crate::dialects::parse::DialectParser;
use crate::dialects::parse::configs::ExpressionConfig;
use crate::dialects::parse::context::ParserContext;
use crate::{OreqlDiagnosticKind, OreqlSyntaxKind};

impl ParserContext<'_> {
  /// [Dispatch handler] Parse `CASE [operand] WHEN cond THEN result ... [ELSE default] END`
  pub fn parse_case_expression<D: DialectParser>(&mut self, config: &ExpressionConfig) {
    self.builder.start_node();
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordCase));
    self.eat_next_significant_token::<D>(); // CASE
    // Optional simple-case operand (not present if next token is WHEN)
    if !self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordWhen) {
      self.parse_expression_binding_power::<D>(config, 0);
    }
    // WHEN ... THEN ... clauses
    while self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordWhen) {
      self.builder.start_node();
      self.eat_next_significant_token::<D>(); // WHEN
      self.parse_expression_binding_power::<D>(config, 0);
      self.eat_if::<D>(OreqlSyntaxKind::KeywordThen);
      self.parse_expression_binding_power::<D>(config, 0);
      self.builder.finish_node(OreqlSyntaxKind::WhenClause);
    }
    // Optional ELSE clause
    if self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordElse) {
      self.builder.start_node();
      self.eat_next_significant_token::<D>(); // ELSE
      self.parse_expression_binding_power::<D>(config, 0);
      self.builder.finish_node(OreqlSyntaxKind::ElseClause);
    }
    self.eat_if::<D>(OreqlSyntaxKind::KeywordEnd);
    self.builder.finish_node(OreqlSyntaxKind::CaseExpression);
  }

  /// [Dispatch handler] Parse `CAST(expr AS type)`
  pub fn parse_cast_expression<D: DialectParser>(&mut self, _config: &ExpressionConfig) {
    self.builder.start_node();
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordCast));
    self.eat_next_significant_token::<D>(); // CAST
    self.expect::<D>(
      OreqlSyntaxKind::LParen,
      OreqlDiagnosticKind::ExpectedToken { expected: "(" },
    );
    D::parse_expression(self);
    self.eat_if::<D>(OreqlSyntaxKind::KeywordAs);
    D::parse_data_type(self);
    self.expect::<D>(
      OreqlSyntaxKind::RParen,
      OreqlDiagnosticKind::ExpectedToken { expected: ")" },
    );
    self.builder.finish_node(OreqlSyntaxKind::CastExpression);
  }

  /// [Dispatch handler] Parse `EXISTS (SELECT ...)`
  pub fn parse_exists_expression<D: DialectParser>(&mut self, _config: &ExpressionConfig) {
    self.builder.start_node();
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordExists));
    self.eat_next_significant_token::<D>(); // EXISTS
    D::parse_expression(self); // subquery as parenthesized expression for now
    self.builder.finish_node(OreqlSyntaxKind::ExistsExpression);
  }

  /// [Dispatch handler] Parse `ANY|SOME|ALL (SELECT ...)`
  pub fn parse_quantified_expression<D: DialectParser>(
    &mut self,
    _config: &ExpressionConfig,
    node_kind: OreqlSyntaxKind,
  ) {
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // ANY / SOME / ALL
    D::parse_expression(self); // subquery as parenthesized expression for now
    self.builder.finish_node(node_kind);
  }

  /// [Dispatch handler] Parse `INTERVAL 'value' unit` or `INTERVAL value unit`
  pub fn parse_interval_literal<D: DialectParser>(&mut self, config: &ExpressionConfig) {
    self.builder.start_node();
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordInterval));
    self.eat_next_significant_token::<D>(); // INTERVAL
    // Value: string or numeric expression
    self.parse_expression_binding_power::<D>(config, 100);
    // Optional unit: DAY, HOUR, MINUTE, SECOND, YEAR, MONTH, etc
    if Self::is_identifier(self.next_significant_kind::<D>(), config.allowed_unquoted) {
      D::parse_identifier(self);
    }
    self.builder.finish_node(OreqlSyntaxKind::IntervalLiteral);
  }

  /// [Dispatch handler] Parse `DATE|TIME|TIMESTAMP 'string'`
  pub fn parse_typed_literal<D: DialectParser>(
    &mut self,
    _config: &ExpressionConfig,
    node_kind: OreqlSyntaxKind,
  ) {
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // DATE / TIME / TIMESTAMP
    // Expect a string literal value
    if self.is_at_significant_kind::<D>(OreqlSyntaxKind::String) {
      self.builder.start_node();
      self.eat_next_significant_token::<D>();
      self.builder.finish_node(OreqlSyntaxKind::StringLiteral);
    }
    self.builder.finish_node(node_kind);
  }

  /// [Dispatch handler] Parse `ROW(expr1, expr2, ...)`
  pub fn parse_row_expression<D: DialectParser>(&mut self, config: &ExpressionConfig) {
    self.builder.start_node();
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordRow));
    self.eat_next_significant_token::<D>(); // ROW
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
    self.builder.finish_node(OreqlSyntaxKind::RowExpression);
  }

  /// [Dispatch handler] Parse `ARRAY[expr1, expr2, ...]` or `ARRAY(subquery)`
  pub fn parse_array_expression<D: DialectParser>(&mut self, config: &ExpressionConfig) {
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // ARRAY / LIST
    if self.is_at_significant_kind::<D>(OreqlSyntaxKind::LBracket) {
      self.eat_next_significant_token::<D>(); // [
      if !self.is_at_significant_kind::<D>(OreqlSyntaxKind::RBracket) {
        self.parse_expression_binding_power::<D>(config, 0);
        while self.eat_if::<D>(OreqlSyntaxKind::Comma) {
          self.parse_expression_binding_power::<D>(config, 0);
        }
      }
      self.expect::<D>(
        OreqlSyntaxKind::RBracket,
        OreqlDiagnosticKind::ExpectedToken { expected: "]" },
      );
    } else if self.is_at_significant_kind::<D>(OreqlSyntaxKind::LParen) {
      self.parse_function_call_args::<D>(config);
    }
    self.builder.finish_node(OreqlSyntaxKind::ArrayExpression);
  }

  /// [Dispatch handler] Parse `MAP { k: v, ... }` or `MAP(k, v, ...)`
  pub fn parse_map_expression<D: DialectParser>(&mut self, config: &ExpressionConfig) {
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // MAP
    if self.is_at_significant_kind::<D>(OreqlSyntaxKind::LBrace) {
      self.eat_next_significant_token::<D>(); // {
      if !self.is_at_significant_kind::<D>(OreqlSyntaxKind::RBrace) {
        self.parse_expression_binding_power::<D>(config, 0);
        while self.eat_if::<D>(OreqlSyntaxKind::Comma) {
          self.parse_expression_binding_power::<D>(config, 0);
        }
      }
      self.expect::<D>(
        OreqlSyntaxKind::RBrace,
        OreqlDiagnosticKind::ExpectedToken { expected: "}" },
      );
    } else if self.is_at_significant_kind::<D>(OreqlSyntaxKind::LParen) {
      self.parse_function_call_args::<D>(config);
    }
    self.builder.finish_node(OreqlSyntaxKind::MapExpression);
  }

  /// [Dispatch handler] Parse `STRUCT(expr1 AS name1, ...)` or `STRUCT<type>(values)`
  pub fn parse_struct_expression<D: DialectParser>(&mut self, config: &ExpressionConfig) {
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // STRUCT
    if self.is_at_significant_kind::<D>(OreqlSyntaxKind::LParen) {
      self.parse_function_call_args::<D>(config);
    }
    self.builder.finish_node(OreqlSyntaxKind::StructExpression);
  }
}
