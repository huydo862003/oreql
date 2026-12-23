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
      // Optional trailing arguments (e.g T-SQL style parameter: CONVERT(type, expr, style))
      while self.eat_if::<D>(OreqlSyntaxKind::Comma) {
        D::parse_expression(self);
      }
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
  pub fn parse_match_against_expression<D: DialectParser>(&mut self, config: &ExpressionConfig) {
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
    // Parse the search string at higher binding power than IN so that `IN BOOLEAN MODE`,
    // `IN NATURAL LANGUAGE MODE`, etc are not consumed as an IN predicate
    let in_prec = config
      .infix_operators
      .get(&[OreqlSyntaxKind::KeywordIn])
      .map(|op| op.precedence)
      .unwrap_or(prec::PREDICATE);
    self.parse_expression_binding_power::<D>(config, in_prec + 1);
    // Consume optional mode modifiers (IN BOOLEAN MODE, IN NATURAL LANGUAGE MODE,
    // WITH QUERY EXPANSION, etc) token by token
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
    debug_assert!(matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::KeywordSubstring | OreqlSyntaxKind::KeywordSubstr
    ));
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

  /* ISO SQL T821 JSON functions */

  /// [Dispatch handler] Parse `JSON_VALUE(doc, path [RETURNING type] [... ON EMPTY] [... ON ERROR])` - ISO SQL T821
  #[inline]
  pub fn parse_json_value_expression<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordJsonValue));
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // JSON_VALUE
    self.expect::<D>(
      OreqlSyntaxKind::LParen,
      OreqlDiagnosticKind::ExpectedToken { expected: "(" },
    );
    D::parse_expression(self); // JSON doc
    if self.eat_if::<D>(OreqlSyntaxKind::Comma) {
      D::parse_expression(self); // path
    }
    // Consume optional trailing clauses (RETURNING type, ON EMPTY/ERROR behavior)
    while !matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::RParen | OreqlSyntaxKind::Eof
    ) {
      self.eat_next_significant_token::<D>();
    }
    self.expect::<D>(
      OreqlSyntaxKind::RParen,
      OreqlDiagnosticKind::ExpectedToken { expected: ")" },
    );
    self
      .builder
      .finish_node(OreqlSyntaxKind::JsonValueExpression);
  }

  /// [Dispatch handler] Parse `JSON_QUERY(doc, path [RETURNING type] [WITH|WITHOUT ARRAY WRAPPER] [... ON EMPTY] [... ON ERROR])` - ISO SQL T821
  #[inline]
  pub fn parse_json_query_expression<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordJsonQuery));
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // JSON_QUERY
    self.expect::<D>(
      OreqlSyntaxKind::LParen,
      OreqlDiagnosticKind::ExpectedToken { expected: "(" },
    );
    D::parse_expression(self); // JSON doc
    if self.eat_if::<D>(OreqlSyntaxKind::Comma) {
      D::parse_expression(self); // path
    }
    while !matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::RParen | OreqlSyntaxKind::Eof
    ) {
      self.eat_next_significant_token::<D>();
    }
    self.expect::<D>(
      OreqlSyntaxKind::RParen,
      OreqlDiagnosticKind::ExpectedToken { expected: ")" },
    );
    self
      .builder
      .finish_node(OreqlSyntaxKind::JsonQueryExpression);
  }

  /// [Dispatch handler] Parse `JSON_EXISTS(doc, path [ON ERROR TRUE|FALSE|UNKNOWN])` - ISO SQL T821
  #[inline]
  pub fn parse_json_exists_expression<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordJsonExists));
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // JSON_EXISTS
    self.expect::<D>(
      OreqlSyntaxKind::LParen,
      OreqlDiagnosticKind::ExpectedToken { expected: "(" },
    );
    D::parse_expression(self); // JSON doc
    if self.eat_if::<D>(OreqlSyntaxKind::Comma) {
      D::parse_expression(self); // path
    }
    while !matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::RParen | OreqlSyntaxKind::Eof
    ) {
      self.eat_next_significant_token::<D>();
    }
    self.expect::<D>(
      OreqlSyntaxKind::RParen,
      OreqlDiagnosticKind::ExpectedToken { expected: ")" },
    );
    self
      .builder
      .finish_node(OreqlSyntaxKind::JsonExistsExpression);
  }

  /// [Dispatch handler] Parse `JSON_ARRAY([val, ...] [NULL|ABSENT ON NULL] [RETURNING type])` - ISO SQL T821
  #[inline]
  pub fn parse_json_array_expression<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordJsonArray));
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // JSON_ARRAY
    self.expect::<D>(
      OreqlSyntaxKind::LParen,
      OreqlDiagnosticKind::ExpectedToken { expected: "(" },
    );
    // Parse comma-separated value list (stop at optional modifiers or close paren)
    if !self.is_at_significant_kind::<D>(OreqlSyntaxKind::RParen) {
      loop {
        // NULL ON NULL or ABSENT ON NULL ends value list
        if matches!(
          self.next_significant_kind::<D>(),
          OreqlSyntaxKind::KeywordNull
            | OreqlSyntaxKind::KeywordAbsent
            | OreqlSyntaxKind::KeywordReturning
        ) {
          break;
        }
        D::parse_expression(self);
        if !self.eat_if::<D>(OreqlSyntaxKind::Comma) {
          break;
        }
      }
    }
    // Consume trailing modifiers (NULL|ABSENT ON NULL, RETURNING type)
    while !matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::RParen | OreqlSyntaxKind::Eof
    ) {
      self.eat_next_significant_token::<D>();
    }
    self.expect::<D>(
      OreqlSyntaxKind::RParen,
      OreqlDiagnosticKind::ExpectedToken { expected: ")" },
    );
    self
      .builder
      .finish_node(OreqlSyntaxKind::JsonArrayExpression);
  }

  /// [Dispatch handler] Parse `JSON_OBJECT([key: val, ...] [NULL|ABSENT ON NULL] [WITH|WITHOUT UNIQUE] [RETURNING type])` - ISO SQL T821
  #[inline]
  pub fn parse_json_object_expression<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordJsonObject));
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // JSON_OBJECT
    self.expect::<D>(
      OreqlSyntaxKind::LParen,
      OreqlDiagnosticKind::ExpectedToken { expected: "(" },
    );
    if !self.is_at_significant_kind::<D>(OreqlSyntaxKind::RParen) {
      loop {
        if matches!(
          self.next_significant_kind::<D>(),
          OreqlSyntaxKind::KeywordNull
            | OreqlSyntaxKind::KeywordAbsent
            | OreqlSyntaxKind::KeywordWith
            | OreqlSyntaxKind::KeywordWithout
            | OreqlSyntaxKind::KeywordReturning
        ) {
          break;
        }
        D::parse_expression(self); // key
        if self.eat_if::<D>(OreqlSyntaxKind::Colon) {
          D::parse_expression(self); // value
        }
        if !self.eat_if::<D>(OreqlSyntaxKind::Comma) {
          break;
        }
      }
    }
    while !matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::RParen | OreqlSyntaxKind::Eof
    ) {
      self.eat_next_significant_token::<D>();
    }
    self.expect::<D>(
      OreqlSyntaxKind::RParen,
      OreqlDiagnosticKind::ExpectedToken { expected: ")" },
    );
    self
      .builder
      .finish_node(OreqlSyntaxKind::JsonObjectExpression);
  }

  /// [Dispatch handler] Parse `JSON_ARRAYAGG(expr [ORDER BY ...] [NULL|ABSENT ON NULL] [RETURNING type])` - ISO SQL T821
  #[inline]
  pub fn parse_json_arrayagg_expression<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordJsonArrayagg));
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // JSON_ARRAYAGG
    self.expect::<D>(
      OreqlSyntaxKind::LParen,
      OreqlDiagnosticKind::ExpectedToken { expected: "(" },
    );
    D::parse_expression(self); // aggregated expression
    // Consume ORDER BY, NULL|ABSENT ON NULL, RETURNING type
    while !matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::RParen | OreqlSyntaxKind::Eof
    ) {
      self.eat_next_significant_token::<D>();
    }
    self.expect::<D>(
      OreqlSyntaxKind::RParen,
      OreqlDiagnosticKind::ExpectedToken { expected: ")" },
    );
    self
      .builder
      .finish_node(OreqlSyntaxKind::JsonArrayaggExpression);
  }

  /// [Dispatch handler] Parse `JSON_OBJECTAGG(key: val [NULL|ABSENT ON NULL] [WITH|WITHOUT UNIQUE] [RETURNING type])` - ISO SQL T821
  #[inline]
  pub fn parse_json_objectagg_expression<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordJsonObjectagg));
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // JSON_OBJECTAGG
    self.expect::<D>(
      OreqlSyntaxKind::LParen,
      OreqlDiagnosticKind::ExpectedToken { expected: "(" },
    );
    D::parse_expression(self); // key
    if self.eat_if::<D>(OreqlSyntaxKind::Colon) {
      D::parse_expression(self); // value
    }
    while !matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::RParen | OreqlSyntaxKind::Eof
    ) {
      self.eat_next_significant_token::<D>();
    }
    self.expect::<D>(
      OreqlSyntaxKind::RParen,
      OreqlDiagnosticKind::ExpectedToken { expected: ")" },
    );
    self
      .builder
      .finish_node(OreqlSyntaxKind::JsonObjectaggExpression);
  }

  /// [Dispatch handler] Parse `NEXT VALUE FOR seq_name [OVER (ORDER BY ...)]` - ISO SQL F402
  #[inline]
  pub fn parse_next_value_for_expression<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordNext));
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // NEXT
    self.eat_next_significant_token::<D>(); // VALUE
    self.eat_next_significant_token::<D>(); // FOR
    D::parse_name_reference(self);
    // Optional OVER clause for use in ordered windowed context
    if self.eat_if::<D>(OreqlSyntaxKind::KeywordOver) {
      D::parse_window_specification(self);
    }
    self
      .builder
      .finish_node(OreqlSyntaxKind::NextValueForExpression);
  }

  /// Parse a single path pattern inside MATCH - node/edge alternation with direction operators and quantifiers
  fn parse_graph_path_pattern<D: DialectParser>(&mut self) {
    self.builder.start_node();
    loop {
      match self.next_significant_kind::<D>() {
        OreqlSyntaxKind::LParen => {
          // Node element pattern: (variable [IS label] [WHERE cond])
          self.builder.start_node();
          self.eat_next_significant_token::<D>(); // (
          // variable name
          if self
            .next_significant_kind::<D>()
            .is_can_be_identifier_group()
          {
            self.eat_next_significant_token::<D>();
          }
          // IS label filter
          if self.next_significant_kind::<D>() == OreqlSyntaxKind::KeywordIs {
            self.builder.start_node();
            self.eat_next_significant_token::<D>(); // IS
            D::parse_name_reference(self); // label_name
            self.builder.finish_node(OreqlSyntaxKind::GraphLabelFilter);
          }
          // colon-prefixed label :label_name
          if self.next_significant_kind::<D>() == OreqlSyntaxKind::Colon {
            self.builder.start_node();
            self.eat_next_significant_token::<D>(); // :
            D::parse_name_reference(self); // label_name
            self.builder.finish_node(OreqlSyntaxKind::GraphLabelFilter);
          }
          // optional WHERE predicate inside pattern
          if self.eat_if::<D>(OreqlSyntaxKind::KeywordWhere) {
            D::parse_expression(self);
          }
          // consume anything else until )
          while !matches!(
            self.next_significant_kind::<D>(),
            OreqlSyntaxKind::RParen | OreqlSyntaxKind::Eof
          ) {
            self.eat_next_significant_token::<D>();
          }
          self.expect::<D>(
            OreqlSyntaxKind::RParen,
            OreqlDiagnosticKind::ExpectedToken { expected: ")" },
          );
          self.builder.finish_node(OreqlSyntaxKind::GraphNodePattern);
        }
        OreqlSyntaxKind::LBracket => {
          // Edge element pattern: [variable [IS label] [quantifier]]
          self.builder.start_node();
          self.eat_next_significant_token::<D>(); // [
          // variable name
          if self
            .next_significant_kind::<D>()
            .is_can_be_identifier_group()
          {
            self.eat_next_significant_token::<D>();
          }
          // IS label filter
          if self.next_significant_kind::<D>() == OreqlSyntaxKind::KeywordIs {
            self.builder.start_node();
            self.eat_next_significant_token::<D>(); // IS
            D::parse_name_reference(self); // label_name
            self.builder.finish_node(OreqlSyntaxKind::GraphLabelFilter);
          }
          // colon-prefixed label :label_name
          if self.next_significant_kind::<D>() == OreqlSyntaxKind::Colon {
            self.builder.start_node();
            self.eat_next_significant_token::<D>(); // :
            D::parse_name_reference(self); // label_name
            self.builder.finish_node(OreqlSyntaxKind::GraphLabelFilter);
          }
          while !matches!(
            self.next_significant_kind::<D>(),
            OreqlSyntaxKind::RBracket | OreqlSyntaxKind::Eof
          ) {
            self.eat_next_significant_token::<D>();
          }
          self.expect::<D>(
            OreqlSyntaxKind::RBracket,
            OreqlDiagnosticKind::ExpectedToken { expected: "]" },
          );
          self.builder.finish_node(OreqlSyntaxKind::GraphEdgePattern);
          // quantifier after edge: {n,m}, {n,}, {n}, +, *, ?
          if self.next_significant_kind::<D>() == OreqlSyntaxKind::LBrace {
            self.builder.start_node();
            self.eat_next_significant_token::<D>(); // {
            while !matches!(
              self.next_significant_kind::<D>(),
              OreqlSyntaxKind::RBrace | OreqlSyntaxKind::Eof
            ) {
              self.eat_next_significant_token::<D>();
            }
            self.eat_if::<D>(OreqlSyntaxKind::RBrace);
            self
              .builder
              .finish_node(OreqlSyntaxKind::GraphPathQuantifier);
          }
        }
        // Direction/concatenation operators: - -> <- ~ ~> <~
        OreqlSyntaxKind::Minus
        | OreqlSyntaxKind::Arrow
        | OreqlSyntaxKind::LRArrow
        | OreqlSyntaxKind::Tilde
        | OreqlSyntaxKind::Lt => {
          self.eat_next_significant_token::<D>();
        }
        // Hop quantifier after direction: {n,m}, {n,}, {n} - SQL:2023 PGQ
        OreqlSyntaxKind::LBrace => {
          self.builder.start_node();
          self.eat_next_significant_token::<D>(); // {
          while !matches!(
            self.next_significant_kind::<D>(),
            OreqlSyntaxKind::RBrace | OreqlSyntaxKind::Eof
          ) {
            self.eat_next_significant_token::<D>();
          }
          self.eat_if::<D>(OreqlSyntaxKind::RBrace); // }
          self
            .builder
            .finish_node(OreqlSyntaxKind::GraphPathQuantifier);
        }
        // Comma separates path patterns; stop here (outer loop handles comma)
        OreqlSyntaxKind::Comma
        | OreqlSyntaxKind::KeywordWhere
        | OreqlSyntaxKind::KeywordColumns
        | OreqlSyntaxKind::RParen
        | OreqlSyntaxKind::Eof
        | OreqlSyntaxKind::CustomStatementDelimiter => break,
        _ => {
          self.eat_next_significant_token::<D>();
        }
      }
    }
    self.builder.finish_node(OreqlSyntaxKind::GraphPathPattern);
  }

  /// [Dispatch handler] Parse `GRAPH TABLE (graph_name MATCH path_pattern [WHERE cond] COLUMNS (...))` - ISO SQL:2023 PGQ Part 16
  #[inline]
  pub fn parse_graph_table_expression<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordGraph));
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // GRAPH
    // Optional TABLE keyword (GRAPH TABLE vs GRAPH_TABLE variant)
    self.eat_if::<D>(OreqlSyntaxKind::KeywordTable);
    self.expect::<D>(
      OreqlSyntaxKind::LParen,
      OreqlDiagnosticKind::ExpectedToken { expected: "(" },
    );
    D::parse_name_reference(self); // graph_name
    // MATCH path_pattern [, path_pattern ...]
    if self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordMatch) {
      self.builder.start_node();
      self.eat_next_significant_token::<D>(); // MATCH
      // Parse comma-separated path patterns
      loop {
        self.parse_graph_path_pattern::<D>();
        if !self.eat_if::<D>(OreqlSyntaxKind::Comma) {
          break;
        }
      }
      self.builder.finish_node(OreqlSyntaxKind::GraphMatchClause);
    }
    // Optional WHERE predicate
    if self.eat_if::<D>(OreqlSyntaxKind::KeywordWhere) {
      D::parse_expression(self);
    }
    // COLUMNS (expr [AS alias], ...)
    if self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordColumns) {
      self.builder.start_node();
      self.eat_next_significant_token::<D>(); // COLUMNS
      self.expect::<D>(
        OreqlSyntaxKind::LParen,
        OreqlDiagnosticKind::ExpectedToken { expected: "(" },
      );
      if !self.is_at_significant_kind::<D>(OreqlSyntaxKind::RParen) {
        loop {
          D::parse_expression(self);
          // optional AS alias or bare alias
          if self.next_significant_kind::<D>() == OreqlSyntaxKind::KeywordAs {
            self.eat_next_significant_token::<D>(); // AS
          }
          if self
            .next_significant_kind::<D>()
            .is_can_be_identifier_group()
          {
            self.eat_next_significant_token::<D>(); // alias
          }
          if !self.eat_if::<D>(OreqlSyntaxKind::Comma) {
            break;
          }
        }
      }
      self.expect::<D>(
        OreqlSyntaxKind::RParen,
        OreqlDiagnosticKind::ExpectedToken { expected: ")" },
      );
      self
        .builder
        .finish_node(OreqlSyntaxKind::GraphColumnsClause);
    }
    self.expect::<D>(
      OreqlSyntaxKind::RParen,
      OreqlDiagnosticKind::ExpectedToken { expected: ")" },
    );
    self
      .builder
      .finish_node(OreqlSyntaxKind::GraphTableExpression);
  }

  /* ISO SQL predicate and normalization special forms */

  /// [Dispatch handler] Parse `UNIQUE (subquery)` - ISO SQL F291 uniqueness predicate
  /// Returns true if the subquery produces no duplicate rows
  #[inline]
  pub fn parse_unique_predicate<D: DialectParser>(&mut self, _config: &ExpressionConfig) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordUnique));
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // UNIQUE
    if self.eat_if::<D>(OreqlSyntaxKind::LParen) {
      D::parse_dml_query_statement(self);
      self.expect::<D>(
        OreqlSyntaxKind::RParen,
        OreqlDiagnosticKind::ExpectedToken { expected: ")" },
      );
    }
    self
      .builder
      .finish_node(OreqlSyntaxKind::UniquePredicateExpression);
  }

  /// [Dispatch handler] Parse `NORMALIZE(string [, NFC|NFD|NFKC|NFKD])` - ISO SQL T011
  #[inline]
  pub fn parse_normalize_expression<D: DialectParser>(&mut self, _config: &ExpressionConfig) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordNormalize));
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // NORMALIZE
    self.expect::<D>(
      OreqlSyntaxKind::LParen,
      OreqlDiagnosticKind::ExpectedToken { expected: "(" },
    );
    D::parse_expression(self);
    // Optional normalization form: NFC, NFD, NFKC, NFKD
    if self.eat_if::<D>(OreqlSyntaxKind::Comma) {
      D::parse_identifier(self);
    }
    self.expect::<D>(
      OreqlSyntaxKind::RParen,
      OreqlDiagnosticKind::ExpectedToken { expected: ")" },
    );
    self
      .builder
      .finish_node(OreqlSyntaxKind::NormalizeExpression);
  }

  /// [Dispatch handler] Parse JSON data type constructor - ISO SQL T801/T802
  ///
  /// Syntax: JSON(string_expr [FORMAT JSON] [WITH UNIQUE KEYS])
  #[inline]
  pub fn parse_json_constructor_expression<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordJson));
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // JSON
    self.expect::<D>(
      OreqlSyntaxKind::LParen,
      OreqlDiagnosticKind::ExpectedToken { expected: "(" },
    );
    D::parse_expression(self); // string expression
    // Optional WITH UNIQUE KEYS (T802)
    if self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordWith) {
      self.eat_next_significant_token::<D>(); // WITH
      self.eat_if::<D>(OreqlSyntaxKind::KeywordUnique);
      self.eat_if::<D>(OreqlSyntaxKind::KeywordKeys);
    }
    self.expect::<D>(
      OreqlSyntaxKind::RParen,
      OreqlDiagnosticKind::ExpectedToken { expected: ")" },
    );
    self.builder.finish_node(OreqlSyntaxKind::CallExpression);
  }
}
