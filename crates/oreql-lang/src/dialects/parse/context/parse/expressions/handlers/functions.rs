//! Handlers for functions with special syntax (EXTRACT, TRIM, SUBSTRING, POSITION, OVERLAY)

use crate::dialects::parse::DialectParser;
use crate::dialects::parse::configs::ExpressionConfig;
use crate::dialects::parse::context::ParserContext;
use crate::{OreqlDiagnosticKind, OreqlSyntaxKind};

impl ParserContext<'_> {
  /// [Dispatch handler] Parse `CONVERT(expr, type)` or `CONVERT(expr USING charset)`
  #[inline]
  pub fn parse_convert_expression<D: DialectParser>(&mut self, _config: &ExpressionConfig) {
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // CONVERT
    self.expect::<D>(
      OreqlSyntaxKind::LParen,
      OreqlDiagnosticKind::ExpectedToken { expected: "(" },
    );
    D::parse_expression(self);
    if self.eat_if::<D>(OreqlSyntaxKind::KeywordUsing) {
      D::parse_identifier(self);
    } else if self.eat_if::<D>(OreqlSyntaxKind::Comma) {
      D::parse_data_type(self);
    }
    self.expect::<D>(
      OreqlSyntaxKind::RParen,
      OreqlDiagnosticKind::ExpectedToken { expected: ")" },
    );
    self.builder.finish_node(OreqlSyntaxKind::ConvertExpression);
  }

  /// [Dispatch handler] Parse `MATCH(col, ...) AGAINST('text' [IN BOOLEAN MODE | ...])`
  #[inline]
  pub fn parse_match_against_expression<D: DialectParser>(&mut self, _config: &ExpressionConfig) {
    self.builder.start_node();
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordMatch));
    self.eat_next_significant_token::<D>(); // MATCH
    self.parse_parenthesized_expression_list::<D>();
    self.expect::<D>(
      OreqlSyntaxKind::KeywordAgainst,
      OreqlDiagnosticKind::ExpectedToken {
        expected: "AGAINST",
      },
    );
    self.expect::<D>(
      OreqlSyntaxKind::LParen,
      OreqlDiagnosticKind::ExpectedToken { expected: "(" },
    );
    D::parse_expression(self);
    // Optional mode keywords (IN BOOLEAN MODE, IN NATURAL LANGUAGE MODE, etc.)
    while !self.is_at_significant_kind::<D>(OreqlSyntaxKind::RParen)
      && !self.is_at_significant_kind::<D>(OreqlSyntaxKind::Eof)
    {
      self.eat_next_significant_token::<D>();
    }
    self.expect::<D>(
      OreqlSyntaxKind::RParen,
      OreqlDiagnosticKind::ExpectedToken { expected: ")" },
    );
    self
      .builder
      .finish_node(OreqlSyntaxKind::MatchAgainstExpression);
  }

  /// [Dispatch handler] Parse `EXTRACT(field FROM expr)` or `EXTRACT(field, expr)`
  #[inline]
  pub fn parse_extract_expression<D: DialectParser>(&mut self, _config: &ExpressionConfig) {
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // EXTRACT
    self.expect::<D>(
      OreqlSyntaxKind::LParen,
      OreqlDiagnosticKind::ExpectedToken { expected: "(" },
    );
    // Field name (YEAR, MONTH, DAY, HOUR, etc.)
    D::parse_identifier(self);
    // FROM or comma separator
    if !self.eat_if::<D>(OreqlSyntaxKind::KeywordFrom) && !self.eat_if::<D>(OreqlSyntaxKind::Comma)
    {
      self.expect::<D>(
        OreqlSyntaxKind::KeywordFrom,
        OreqlDiagnosticKind::ExpectedToken { expected: "FROM" },
      );
    }
    D::parse_expression(self);
    self.expect::<D>(
      OreqlSyntaxKind::RParen,
      OreqlDiagnosticKind::ExpectedToken { expected: ")" },
    );
    self.builder.finish_node(OreqlSyntaxKind::ExtractExpression);
  }

  /// [Dispatch handler] Parse `TRIM([LEADING|TRAILING|BOTH] [chars FROM] str)` or `TRIM(str, chars)`
  #[inline]
  pub fn parse_trim_expression<D: DialectParser>(&mut self, _config: &ExpressionConfig) {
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
    D::parse_expression(self);
    // Optional FROM clause
    if self.eat_if::<D>(OreqlSyntaxKind::KeywordFrom) {
      D::parse_expression(self);
    }
    // Optional comma-separated form
    while self.eat_if::<D>(OreqlSyntaxKind::Comma) {
      D::parse_expression(self);
    }
    self.expect::<D>(
      OreqlSyntaxKind::RParen,
      OreqlDiagnosticKind::ExpectedToken { expected: ")" },
    );
    self.builder.finish_node(OreqlSyntaxKind::TrimExpression);
  }

  /// [Dispatch handler] Parse `SUBSTRING(str FROM start [FOR len])` or `SUBSTRING(str, start, len)`
  #[inline]
  pub fn parse_substring_expression<D: DialectParser>(&mut self, _config: &ExpressionConfig) {
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // SUBSTRING
    self.expect::<D>(
      OreqlSyntaxKind::LParen,
      OreqlDiagnosticKind::ExpectedToken { expected: "(" },
    );
    D::parse_expression(self);
    if self.eat_if::<D>(OreqlSyntaxKind::KeywordFrom) {
      D::parse_expression(self);
      if self.eat_if::<D>(OreqlSyntaxKind::KeywordFor) {
        D::parse_expression(self);
      }
    } else {
      while self.eat_if::<D>(OreqlSyntaxKind::Comma) {
        D::parse_expression(self);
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
  #[inline]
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
    D::parse_expression(self);
    self.expect::<D>(
      OreqlSyntaxKind::RParen,
      OreqlDiagnosticKind::ExpectedToken { expected: ")" },
    );
    self
      .builder
      .finish_node(OreqlSyntaxKind::PositionExpression);
  }

  /// [Dispatch handler] Parse `OVERLAY(str PLACING repl FROM pos [FOR len])`
  #[inline]
  pub fn parse_overlay_expression<D: DialectParser>(&mut self, _config: &ExpressionConfig) {
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // OVERLAY
    self.expect::<D>(
      OreqlSyntaxKind::LParen,
      OreqlDiagnosticKind::ExpectedToken { expected: "(" },
    );
    D::parse_expression(self);
    // PLACING is tokenized as Identifier
    self.expect::<D>(
      OreqlSyntaxKind::Identifier,
      OreqlDiagnosticKind::ExpectedToken {
        expected: "PLACING",
      },
    );
    D::parse_expression(self);
    if self.eat_if::<D>(OreqlSyntaxKind::KeywordFrom) {
      D::parse_expression(self);
    }
    if self.eat_if::<D>(OreqlSyntaxKind::KeywordFor) {
      D::parse_expression(self);
    }
    self.expect::<D>(
      OreqlSyntaxKind::RParen,
      OreqlDiagnosticKind::ExpectedToken { expected: ")" },
    );
    self.builder.finish_node(OreqlSyntaxKind::OverlayExpression);
  }
}
