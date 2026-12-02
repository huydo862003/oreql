//! Handlers for functions with special syntax (EXTRACT, TRIM, SUBSTRING, POSITION, OVERLAY)

use crate::dialects::parse::DialectParser;
use crate::dialects::parse::configs::ExpressionConfig;
use crate::dialects::parse::context::ParserContext;
use crate::{OreqlDiagnosticKind, OreqlSyntaxKind};

impl ParserContext<'_> {
  /// [Dispatch handler] Parse `EXTRACT(field FROM expr)` or `EXTRACT(field, expr)`
  pub fn parse_extract_expression<D: DialectParser>(&mut self, config: &ExpressionConfig) {
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // EXTRACT
    self.expect::<D>(
      OreqlSyntaxKind::LParen,
      OreqlDiagnosticKind::ExpectedToken { expected: "(" },
    );
    // Field name (YEAR, MONTH, DAY, HOUR, etc.)
    D::parse_identifier(self);
    // FROM or comma
    if !self.eat_if::<D>(OreqlSyntaxKind::KeywordFrom) {
      self.eat_if::<D>(OreqlSyntaxKind::Comma);
    }
    self.parse_expression_binding_power::<D>(config, 0);
    self.expect::<D>(
      OreqlSyntaxKind::RParen,
      OreqlDiagnosticKind::ExpectedToken { expected: ")" },
    );
    self.builder.finish_node(OreqlSyntaxKind::ExtractExpression);
  }

  /// [Dispatch handler] Parse `TRIM([LEADING|TRAILING|BOTH] [chars FROM] str)` or `TRIM(str, chars)`
  pub fn parse_trim_expression<D: DialectParser>(&mut self, config: &ExpressionConfig) {
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // TRIM
    self.expect::<D>(
      OreqlSyntaxKind::LParen,
      OreqlDiagnosticKind::ExpectedToken { expected: "(" },
    );
    // Optional position keyword (LEADING, TRAILING, BOTH)
    if matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::KeywordLeading
        | OreqlSyntaxKind::KeywordTrailing
        | OreqlSyntaxKind::KeywordBoth
    ) {
      self.eat_next_significant_token::<D>();
    }
    self.parse_expression_binding_power::<D>(config, 0);
    // Optional FROM clause
    if self.eat_if::<D>(OreqlSyntaxKind::KeywordFrom) {
      self.parse_expression_binding_power::<D>(config, 0);
    }
    // Optional comma-separated form
    while self.eat_if::<D>(OreqlSyntaxKind::Comma) {
      self.parse_expression_binding_power::<D>(config, 0);
    }
    self.expect::<D>(
      OreqlSyntaxKind::RParen,
      OreqlDiagnosticKind::ExpectedToken { expected: ")" },
    );
    self.builder.finish_node(OreqlSyntaxKind::TrimExpression);
  }

  /// [Dispatch handler] Parse `SUBSTRING(str FROM start [FOR len])` or `SUBSTRING(str, start, len)`
  pub fn parse_substring_expression<D: DialectParser>(&mut self, config: &ExpressionConfig) {
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // SUBSTRING
    self.expect::<D>(
      OreqlSyntaxKind::LParen,
      OreqlDiagnosticKind::ExpectedToken { expected: "(" },
    );
    self.parse_expression_binding_power::<D>(config, 0);
    if self.eat_if::<D>(OreqlSyntaxKind::KeywordFrom) {
      self.parse_expression_binding_power::<D>(config, 0);
      if self.eat_if::<D>(OreqlSyntaxKind::KeywordFor) {
        self.parse_expression_binding_power::<D>(config, 0);
      }
    } else {
      while self.eat_if::<D>(OreqlSyntaxKind::Comma) {
        self.parse_expression_binding_power::<D>(config, 0);
      }
    }
    self.expect::<D>(
      OreqlSyntaxKind::RParen,
      OreqlDiagnosticKind::ExpectedToken { expected: ")" },
    );
    self
      .builder
      .finish_node(OreqlSyntaxKind::SubstringExpression);
  }

  /// [Dispatch handler] Parse `POSITION(substr IN str)` or `POSITION(substr, str)`
  pub fn parse_position_expression<D: DialectParser>(&mut self, config: &ExpressionConfig) {
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // POSITION
    self.expect::<D>(
      OreqlSyntaxKind::LParen,
      OreqlDiagnosticKind::ExpectedToken { expected: "(" },
    );
    // Parse substr at higher binding power to prevent IN from being captured as an infix
    self.parse_expression_binding_power::<D>(config, 51);
    if !self.eat_if::<D>(OreqlSyntaxKind::KeywordIn) {
      self.eat_if::<D>(OreqlSyntaxKind::Comma);
    }
    self.parse_expression_binding_power::<D>(config, 0);
    self.expect::<D>(
      OreqlSyntaxKind::RParen,
      OreqlDiagnosticKind::ExpectedToken { expected: ")" },
    );
    self
      .builder
      .finish_node(OreqlSyntaxKind::PositionExpression);
  }

  /// [Dispatch handler] Parse `OVERLAY(str PLACING repl FROM pos [FOR len])`
  pub fn parse_overlay_expression<D: DialectParser>(&mut self, config: &ExpressionConfig) {
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // OVERLAY
    self.expect::<D>(
      OreqlSyntaxKind::LParen,
      OreqlDiagnosticKind::ExpectedToken { expected: "(" },
    );
    self.parse_expression_binding_power::<D>(config, 0);
    // PLACING is tokenized as Identifier
    self.eat_if::<D>(OreqlSyntaxKind::Identifier);
    self.parse_expression_binding_power::<D>(config, 0);
    if self.eat_if::<D>(OreqlSyntaxKind::KeywordFrom) {
      self.parse_expression_binding_power::<D>(config, 0);
    }
    if self.eat_if::<D>(OreqlSyntaxKind::KeywordFor) {
      self.parse_expression_binding_power::<D>(config, 0);
    }
    self.expect::<D>(
      OreqlSyntaxKind::RParen,
      OreqlDiagnosticKind::ExpectedToken { expected: ")" },
    );
    self.builder.finish_node(OreqlSyntaxKind::OverlayExpression);
  }
}
