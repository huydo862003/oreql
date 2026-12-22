//! Handlers for keyword-triggered atom expressions (CASE, CAST, EXISTS, etc.)

use crate::base_dialect::DialectParser;
use crate::base_dialect::context::ParserContext;
use crate::base_dialect::context::parse::expressions::ExpressionConfig;
use crate::{OreqlDiagnosticKind, OreqlSyntaxKind};

impl ParserContext<'_> {
  /// [Dispatch handler] Parse `CASE [operand] WHEN cond THEN result ... [ELSE default] END`
  pub fn parse_case_expression<D: DialectParser>(&mut self, _config: &ExpressionConfig) {
    self.builder.start_node();
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordCase));
    self.eat_next_significant_token::<D>(); // CASE
    // Optional simple-case operand (not present if next token is WHEN, ELSE, END, or EOF)
    if !matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::KeywordWhen
        | OreqlSyntaxKind::KeywordElse
        | OreqlSyntaxKind::KeywordEnd
        | OreqlSyntaxKind::Eof
    ) {
      D::parse_expression(self);
    }
    // WHEN ... THEN ... clauses (at least one required)
    let mut has_when = false;
    while self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordWhen) {
      has_when = true;
      self.builder.start_node();
      self.eat_next_significant_token::<D>(); // WHEN
      D::parse_expression(self);
      // F263: comma-separated predicates in WHEN clause - `CASE x WHEN 1, 2 THEN ...`
      while self.eat_if::<D>(OreqlSyntaxKind::Comma) {
        D::parse_expression(self);
      }
      self.expect::<D>(
        OreqlSyntaxKind::KeywordThen,
        OreqlDiagnosticKind::ExpectedToken { expected: "THEN" },
      );
      D::parse_expression(self);
      self.builder.finish_node(OreqlSyntaxKind::WhenClause);
    }
    if !has_when {
      let range = self.peek_next_significant_token::<D>().string;
      self.emit_error(
        OreqlDiagnosticKind::ExpectedToken { expected: "WHEN" },
        range.start_byte_offset,
        range.end_byte_offset,
      );
    }
    // Optional ELSE clause
    if self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordElse) {
      self.builder.start_node();
      self.eat_next_significant_token::<D>(); // ELSE
      D::parse_expression(self);
      self.builder.finish_node(OreqlSyntaxKind::ElseClause);
    }
    self.expect::<D>(
      OreqlSyntaxKind::KeywordEnd,
      OreqlDiagnosticKind::ExpectedToken { expected: "END" },
    );
    self.builder.finish_node(OreqlSyntaxKind::CaseExpression);
  }

  /* Cast expressions */

  /// [Dispatch handler] Parse `TRY_CAST(expr AS type [FORMAT fmt])` or `SAFE_CAST(expr AS type [FORMAT fmt])`
  pub fn parse_try_cast_expression<D: DialectParser>(&mut self, _config: &ExpressionConfig) {
    debug_assert!(matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::KeywordTryCast | OreqlSyntaxKind::KeywordSafeCast
    ));
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // TRY_CAST / SAFE_CAST
    self.expect::<D>(
      OreqlSyntaxKind::LParen,
      OreqlDiagnosticKind::ExpectedToken { expected: "(" },
    );
    self.builder.start_node();
    D::parse_expression(self);
    self.expect::<D>(
      OreqlSyntaxKind::KeywordAs,
      OreqlDiagnosticKind::ExpectedToken { expected: "AS" },
    );
    D::parse_data_type(self);
    if self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordFormat) {
      self.builder.start_node();
      self.eat_next_significant_token::<D>(); // FORMAT
      D::parse_expression(self);
      self.builder.finish_node(OreqlSyntaxKind::FormatClause);
    }
    self
      .builder
      .finish_node(OreqlSyntaxKind::CastArgumentSpecialForm);
    self.expect::<D>(
      OreqlSyntaxKind::RParen,
      OreqlDiagnosticKind::ExpectedToken { expected: ")" },
    );
    self.builder.finish_node(OreqlSyntaxKind::CallExpression);
  }

  /// [Dispatch handler] Parse `CAST(expr AS type [FORMAT fmt])`
  pub fn parse_cast_expression<D: DialectParser>(&mut self, _config: &ExpressionConfig) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordCast));
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // CAST
    self.expect::<D>(
      OreqlSyntaxKind::LParen,
      OreqlDiagnosticKind::ExpectedToken { expected: "(" },
    );
    self.builder.start_node();
    D::parse_expression(self);
    self.expect::<D>(
      OreqlSyntaxKind::KeywordAs,
      OreqlDiagnosticKind::ExpectedToken { expected: "AS" },
    );
    D::parse_data_type(self);
    if self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordFormat) {
      self.builder.start_node();
      self.eat_next_significant_token::<D>(); // FORMAT
      D::parse_expression(self);
      self.builder.finish_node(OreqlSyntaxKind::FormatClause);
    }
    self
      .builder
      .finish_node(OreqlSyntaxKind::CastArgumentSpecialForm);
    self.expect::<D>(
      OreqlSyntaxKind::RParen,
      OreqlDiagnosticKind::ExpectedToken { expected: ")" },
    );
    self.builder.finish_node(OreqlSyntaxKind::CallExpression);
  }

  /* Subquery expressions */

  /// [Dispatch handler] Parse `EXISTS (SELECT ...)`
  pub fn parse_exists_expression<D: DialectParser>(&mut self, _config: &ExpressionConfig) {
    self.builder.start_node();
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordExists));
    self.eat_next_significant_token::<D>(); // EXISTS
    self.parse_parenthesized_subquery_or_expression::<D>();
    self.builder.finish_node(OreqlSyntaxKind::ExistsExpression);
  }

  /// [Dispatch handler] Parse `ANY|SOME|ALL (SELECT ...)`
  pub fn parse_quantified_expression<D: DialectParser>(
    &mut self,
    _config: &ExpressionConfig,
    node_kind: OreqlSyntaxKind,
  ) {
    self.builder.start_node();
    debug_assert!(matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::KeywordAny | OreqlSyntaxKind::KeywordSome | OreqlSyntaxKind::KeywordAll
    ));
    self.eat_next_significant_token::<D>(); // ANY / SOME / ALL
    self.parse_parenthesized_subquery_or_expression::<D>();
    self.builder.finish_node(node_kind);
  }

  /// Parse `(SELECT ...)` as a SubqueryExpression or fall back to a regular expression
  fn parse_parenthesized_subquery_or_expression<D: DialectParser>(&mut self) {
    if self.is_at_significant_kind::<D>(OreqlSyntaxKind::LParen) {
      let after_paren = self.get_token_index_of_nth_significant::<D>(1);
      let inner_kind = self.peek_nth_token::<D>(after_paren).kind;
      if matches!(
        inner_kind,
        OreqlSyntaxKind::KeywordSelect | OreqlSyntaxKind::KeywordWith
      ) {
        self.builder.start_node(); // SubqueryExpression
        self.eat_next_significant_token::<D>(); // (
        D::parse_dml_query_statement(self);
        self.expect::<D>(
          OreqlSyntaxKind::RParen,
          OreqlDiagnosticKind::ExpectedToken { expected: ")" },
        );
        self
          .builder
          .finish_node(OreqlSyntaxKind::SubqueryExpression);
        return;
      }
    }
    D::parse_expression(self);
  }

  /* Literal expressions */

  /// [Dispatch handler] Parse `INTERVAL 'value' unit` or `INTERVAL value unit`
  pub fn parse_interval_literal<D: DialectParser>(&mut self, config: &ExpressionConfig) {
    self.builder.start_node();
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordInterval));
    self.eat_next_significant_token::<D>(); // INTERVAL
    // Value: string or numeric expression
    self.parse_expression_binding_power::<D>(config, 100);
    // Optional unit: DAY, HOUR, MINUTE, SECOND, YEAR, MONTH, etc
    if Self::is_identifier(
      self.next_significant_kind::<D>(),
      config.allowed_unquoted,
    ) {
      D::parse_identifier(self);
      // Optional TO unit qualifier: YEAR TO MONTH, DAY TO SECOND, etc
      if self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordTo) {
        self.eat_next_significant_token::<D>(); // TO
        D::parse_identifier(self); // MONTH, SECOND, etc
      }
    }
    self.builder.finish_node(OreqlSyntaxKind::IntervalLiteral);
  }

  /// [Dispatch handler] Parse `DATE|TIME|TIMESTAMP 'string'` or `DATE|TIME|TIMESTAMP(args)` as function call
  pub fn parse_typed_literal<D: DialectParser>(
    &mut self,
    _config: &ExpressionConfig,
    node_kind: OreqlSyntaxKind,
  ) {
    debug_assert!(matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::KeywordDate
        | OreqlSyntaxKind::KeywordTime
        | OreqlSyntaxKind::KeywordTimestamp
    ));
    // Peek ahead: if followed by '(' parse as function call
    let is_function_call = self.peek_nth_significant_token::<D>(1).kind == OreqlSyntaxKind::LParen;
    if is_function_call {
      self.builder.start_node(); // CallExpression
      self.eat_next_significant_token::<D>(); // DATE / TIME / TIMESTAMP
      D::parse_function_call_args(self);
      self.builder.finish_node(OreqlSyntaxKind::CallExpression);
    } else {
      self.builder.start_node(); // typed literal
      self.eat_next_significant_token::<D>(); // DATE / TIME / TIMESTAMP
      if self.is_at_significant_kind::<D>(OreqlSyntaxKind::String) {
        self.builder.start_node();
        self.eat_next_significant_token::<D>();
        self.builder.finish_node(OreqlSyntaxKind::StringLiteral);
      } else {
        self.expect::<D>(
          OreqlSyntaxKind::String,
          OreqlDiagnosticKind::ExpectedToken {
            expected: "string literal",
          },
        );
      }
      self.builder.finish_node(node_kind);
    }
  }

  /* Collection and composite expressions */

  /// [Dispatch handler] Parse `ROW(expr1, expr2, ...)`
  pub fn parse_row_expression<D: DialectParser>(&mut self, _config: &ExpressionConfig) {
    self.builder.start_node();
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordRow));
    self.eat_next_significant_token::<D>(); // ROW
    self.parse_parenthesized_expression_list::<D>();
    self.builder.finish_node(OreqlSyntaxKind::RowExpression);
  }

  /// [Dispatch handler] Parse `ARRAY[expr1, expr2, ...]` or `ARRAY(subquery)`
  pub fn parse_array_expression<D: DialectParser>(&mut self, _config: &ExpressionConfig) {
    self.builder.start_node();
    debug_assert!(matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::KeywordArray | OreqlSyntaxKind::KeywordList
    ));
    self.eat_next_significant_token::<D>(); // ARRAY / LIST
    if self.is_at_significant_kind::<D>(OreqlSyntaxKind::LBracket) {
      self.eat_next_significant_token::<D>(); // [
      if !self.is_at_significant_kind::<D>(OreqlSyntaxKind::RBracket) {
        D::parse_expression(self);
        while self.eat_if::<D>(OreqlSyntaxKind::Comma) {
          D::parse_expression(self);
        }
      }
      self.expect::<D>(
        OreqlSyntaxKind::RBracket,
        OreqlDiagnosticKind::ExpectedToken { expected: "]" },
      );
    } else if self.is_at_significant_kind::<D>(OreqlSyntaxKind::LParen) {
      let after_paren = self.get_token_index_of_nth_significant::<D>(1);
      let inner_kind = self.peek_nth_token::<D>(after_paren).kind;
      if matches!(
        inner_kind,
        OreqlSyntaxKind::KeywordSelect | OreqlSyntaxKind::KeywordWith
      ) {
        self.builder.start_node();
        self.eat_next_significant_token::<D>(); // (
        D::parse_dml_query_statement(self);
        self.expect::<D>(
          OreqlSyntaxKind::RParen,
          OreqlDiagnosticKind::ExpectedToken { expected: ")" },
        );
        self
          .builder
          .finish_node(OreqlSyntaxKind::SubqueryExpression);
      } else {
        D::parse_function_call_args(self);
      }
    } else {
      self.expect::<D>(
        OreqlSyntaxKind::LBracket,
        OreqlDiagnosticKind::ExpectedToken { expected: "[" },
      );
    }
    self.builder.finish_node(OreqlSyntaxKind::ArrayExpression);
  }

  /// [Dispatch handler] Parse `MAP { k: v, ... }` or `MAP(k, v, ...)`
  pub fn parse_map_expression<D: DialectParser>(&mut self, _config: &ExpressionConfig) {
    self.builder.start_node();
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordMap));
    self.eat_next_significant_token::<D>(); // MAP
    if self.is_at_significant_kind::<D>(OreqlSyntaxKind::LBrace) {
      self.eat_next_significant_token::<D>(); // {
      if !self.is_at_significant_kind::<D>(OreqlSyntaxKind::RBrace) {
        D::parse_expression(self);
        while self.eat_if::<D>(OreqlSyntaxKind::Comma) {
          D::parse_expression(self);
        }
      }
      self.expect::<D>(
        OreqlSyntaxKind::RBrace,
        OreqlDiagnosticKind::ExpectedToken { expected: "}" },
      );
    } else if self.is_at_significant_kind::<D>(OreqlSyntaxKind::LParen) {
      D::parse_function_call_args(self);
    } else {
      self.expect::<D>(
        OreqlSyntaxKind::LBrace,
        OreqlDiagnosticKind::ExpectedToken { expected: "{" },
      );
    }
    self.builder.finish_node(OreqlSyntaxKind::MapExpression);
  }

  /// [Dispatch handler] Parse `STRUCT(expr1 AS name1, ...)` or `STRUCT<type>(values)`
  pub fn parse_struct_expression<D: DialectParser>(&mut self, _config: &ExpressionConfig) {
    self.builder.start_node();
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordStruct));
    self.eat_next_significant_token::<D>(); // STRUCT
    if self.is_at_significant_kind::<D>(OreqlSyntaxKind::LParen) {
      D::parse_function_call_args(self);
    } else {
      self.expect::<D>(
        OreqlSyntaxKind::LParen,
        OreqlDiagnosticKind::ExpectedToken { expected: "(" },
      );
    }
    self.builder.finish_node(OreqlSyntaxKind::StructExpression);
  }
}
