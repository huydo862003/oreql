//! Handlers for functions with special argument syntax (EXTRACT, TRIM, SUBSTRING, POSITION, OVERLAY)

use crate::base_dialect::DialectParser;
use crate::base_dialect::context::ParserContext;
use crate::base_dialect::context::parse::expressions::ExpressionConfig;
use crate::base_dialect::prec;
use crate::{OreqlDiagnosticKind, OreqlSyntaxKind};

impl ParserContext<'_> {
  /// [Dispatch handler] Parse `CONVERT(expr, type)` or `CONVERT(expr USING charset)`
  #[inline]
  pub fn parse_convert_expression<D: DialectParser>(&mut self, _config: &ExpressionConfig) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordConvert));
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // CONVERT
    self.expect::<D>(
      OreqlSyntaxKind::LParen,
      OreqlDiagnosticKind::ExpectedToken { expected: "(" },
    );
    self.builder.start_node();
    D::parse_expression(self);
    if self.eat_if::<D>(OreqlSyntaxKind::KeywordUsing) {
      D::parse_identifier(self);
    } else if self.eat_if::<D>(OreqlSyntaxKind::Comma) {
      D::parse_data_type(self);
    }
    self
      .builder
      .finish_node(OreqlSyntaxKind::ConvertArgumentSpecialForm);
    self.expect::<D>(
      OreqlSyntaxKind::RParen,
      OreqlDiagnosticKind::ExpectedToken { expected: ")" },
    );
    self.builder.finish_node(OreqlSyntaxKind::CallExpression);
  }



  /* Full-text search */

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



  /* Standard SQL special-form functions */

  /// [Dispatch handler] Parse `EXTRACT(field FROM expr)` or `EXTRACT(field, expr)`
  #[inline]
  pub fn parse_extract_expression<D: DialectParser>(&mut self, _config: &ExpressionConfig) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordExtract));
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // EXTRACT
    self.expect::<D>(
      OreqlSyntaxKind::LParen,
      OreqlDiagnosticKind::ExpectedToken { expected: "(" },
    );
    self.builder.start_node();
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
    self
      .builder
      .finish_node(OreqlSyntaxKind::ExtractArgumentSpecialForm);
    self.expect::<D>(
      OreqlSyntaxKind::RParen,
      OreqlDiagnosticKind::ExpectedToken { expected: ")" },
    );
    self.builder.finish_node(OreqlSyntaxKind::CallExpression);
  }


  /// [Dispatch handler] Parse `TRIM([LEADING|TRAILING|BOTH] [chars FROM] str)` or `TRIM(str, chars)`
  #[inline]
  pub fn parse_trim_expression<D: DialectParser>(&mut self, _config: &ExpressionConfig) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordTrim));
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // TRIM
    self.expect::<D>(
      OreqlSyntaxKind::LParen,
      OreqlDiagnosticKind::ExpectedToken { expected: "(" },
    );
    let has_special_form = matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::KeywordLeading
        | OreqlSyntaxKind::KeywordTrailing
        | OreqlSyntaxKind::KeywordBoth
    );
    // Peek ahead: if we have LEADING/TRAILING/BOTH, or the expr is followed by FROM, it's special
    // We always wrap in TrimArgumentSpecialForm since TRIM syntax is always keyword-special
    self.builder.start_node();
    if has_special_form {
      self.eat_next_significant_token::<D>(); // LEADING | TRAILING | BOTH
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
    self
      .builder
      .finish_node(OreqlSyntaxKind::TrimArgumentSpecialForm);
    self.expect::<D>(
      OreqlSyntaxKind::RParen,
      OreqlDiagnosticKind::ExpectedToken { expected: ")" },
    );
    self.builder.finish_node(OreqlSyntaxKind::CallExpression);
  }


  /// [Dispatch handler] Parse `SUBSTRING(str FROM start [FOR len])` or `SUBSTRING(str, start, len)`
  #[inline]
  pub fn parse_substring_expression<D: DialectParser>(&mut self, _config: &ExpressionConfig) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordSubstring));
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // SUBSTRING
    self.expect::<D>(
      OreqlSyntaxKind::LParen,
      OreqlDiagnosticKind::ExpectedToken { expected: "(" },
    );
    self.builder.start_node();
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
    self
      .builder
      .finish_node(OreqlSyntaxKind::SubstringArgumentSpecialForm);
    self.expect::<D>(
      OreqlSyntaxKind::RParen,
      OreqlDiagnosticKind::ExpectedToken { expected: ")" },
    );
    self.builder.finish_node(OreqlSyntaxKind::CallExpression);
  }


  /// [Dispatch handler] Parse `POSITION(substr IN str)` or `POSITION(substr, str)`
  #[inline]
  pub fn parse_position_expression<D: DialectParser>(&mut self, config: &ExpressionConfig) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordPosition));
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // POSITION
    self.expect::<D>(
      OreqlSyntaxKind::LParen,
      OreqlDiagnosticKind::ExpectedToken { expected: "(" },
    );
    self.builder.start_node();
    // Parse substr stopping before IN using the dialect's actual IN precedence in case it is overridden
    let in_prec = config
      .infix_operators
      .get(&[OreqlSyntaxKind::KeywordIn])
      .map(|op| op.precedence)
      .unwrap_or(prec::PREDICATE);
    self.parse_expression_binding_power::<D>(config, in_prec + 1);
    if !self.eat_if::<D>(OreqlSyntaxKind::KeywordIn) && !self.eat_if::<D>(OreqlSyntaxKind::Comma) {
      self.expect::<D>(
        OreqlSyntaxKind::KeywordIn,
        OreqlDiagnosticKind::ExpectedToken { expected: "IN" },
      );
    }
    D::parse_expression(self);
    self
      .builder
      .finish_node(OreqlSyntaxKind::PositionArgumentSpecialForm);
    self.expect::<D>(
      OreqlSyntaxKind::RParen,
      OreqlDiagnosticKind::ExpectedToken { expected: ")" },
    );
    self.builder.finish_node(OreqlSyntaxKind::CallExpression);
  }


  /// [Dispatch handler] Parse `OVERLAY(str PLACING repl FROM pos [FOR len])`
  #[inline]
  pub fn parse_overlay_expression<D: DialectParser>(&mut self, _config: &ExpressionConfig) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordOverlay));
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // OVERLAY
    self.expect::<D>(
      OreqlSyntaxKind::LParen,
      OreqlDiagnosticKind::ExpectedToken { expected: "(" },
    );
    self.builder.start_node();
    D::parse_expression(self);
    if self.expect::<D>(
      OreqlSyntaxKind::KeywordPlacing,
      OreqlDiagnosticKind::ExpectedToken {
        expected: "PLACING",
      },
    ) {
      D::parse_expression(self);
    } else {
      // Silently recover inside OVERLAY(...) up to FROM, FOR, or ) to avoid cascading errors
      self.consume_error_tokens_until::<D>(|kind| {
        matches!(
          kind,
          OreqlSyntaxKind::KeywordFrom | OreqlSyntaxKind::KeywordFor | OreqlSyntaxKind::RParen
        )
      });
    }
    self.expect::<D>(
      OreqlSyntaxKind::KeywordFrom,
      OreqlDiagnosticKind::ExpectedToken { expected: "FROM" },
    );
    D::parse_expression(self);
    if self.eat_if::<D>(OreqlSyntaxKind::KeywordFor) {
      D::parse_expression(self);
    }
    self
      .builder
      .finish_node(OreqlSyntaxKind::OverlayArgumentSpecialForm);
    self.expect::<D>(
      OreqlSyntaxKind::RParen,
      OreqlDiagnosticKind::ExpectedToken { expected: ")" },
    );
    self.builder.finish_node(OreqlSyntaxKind::CallExpression);
  }
}
