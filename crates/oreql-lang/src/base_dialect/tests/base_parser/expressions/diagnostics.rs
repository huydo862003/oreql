use super::*;

use crate::base_dialect::DialectParser;
use crate::base_dialect::context::ParserContext;
use crate::types::{OreqlDiagnosticKind, OreqlStringPool, OreqlSyntaxKind};

/// DATE without string literal emits a diagnostic
#[test]
fn date_missing_string_emits_error() {
  assert_expression!(
    "DATE 42",
    r#"(DateLiteral
  (KeywordDate "DATE"))"#,
    vec![OreqlDiagnosticKind::ExpectedToken {
      expected: "string literal"
    }]
  );
}

/// ARRAY without bracket or paren emits a diagnostic
#[test]
fn array_missing_delimiter_emits_error() {
  assert_expression!(
    "ARRAY foo",
    r#"(ArrayExpression
  (KeywordArray "ARRAY"))"#,
    vec![OreqlDiagnosticKind::ExpectedToken { expected: "[" }]
  );
}

/// IS DISTINCT without FROM emits a diagnostic
#[test]
fn is_distinct_missing_from_emits_error() {
  assert_expression!(
    "x IS DISTINCT 1",
    r#"(IsExpression
  (ColumnReference
    (Identifier "x"))
  (Whitespace " ")
  (KeywordIs "IS")
  (Whitespace " ")
  (KeywordDistinct "DISTINCT")
  (NumberLiteral
    (Whitespace " ")
    (Number "1")))"#,
    vec![OreqlDiagnosticKind::ExpectedToken { expected: "FROM" }]
  );
}

/// FILTER without WHERE emits a diagnostic
#[test]
fn filter_missing_where_emits_error() {
  assert_expression!(
    "count(*) FILTER (1 + 2)",
    r#"(FilterExpression
  (FunctionCall
    (ColumnReference
      (Identifier "count"))
    (LParen "(")
    (StarExpression
      (Star "*"))
    (RParen ")"))
  (Whitespace " ")
  (KeywordFilter "FILTER")
  (Whitespace " ")
  (LParen "(")
  (BinaryExpression
    (NumberLiteral
      (Number "1"))
    (Operator
      (Whitespace " ")
      (Plus "+"))
    (NumberLiteral
      (Whitespace " ")
      (Number "2")))
  (RParen ")"))"#,
    vec![OreqlDiagnosticKind::ExpectedToken { expected: "WHERE" }]
  );
}

/// MATCH without AGAINST emits a diagnostic
#[test]
fn match_missing_against_emits_error() {
  assert_expression!(
    "MATCH(a)",
    r#"(MatchAgainstExpression
  (KeywordMatch "MATCH")
  (LParen "(")
  (ColumnReference
    (Identifier "a"))
  (RParen ")"))"#,
    vec![
      OreqlDiagnosticKind::ExpectedToken {
        expected: "AGAINST"
      },
      OreqlDiagnosticKind::ExpectedToken { expected: "(" },
      OreqlDiagnosticKind::ExpectedExpression,
      OreqlDiagnosticKind::ExpectedToken { expected: ")" },
    ]
  );
}

#[test]
fn overlay_missing_placing_emits_diagnostic() {
  let pool = OreqlStringPool::new("SELECT OVERLAY('abc' WRONG 'x' FROM 1)");
  let mut ctx = ParserContext::new(&pool);
  TestBaseDialect::parse_statement(&mut ctx);
  assert_eq!(
    ctx
      .diagnostics
      .iter()
      .map(|diag| &diag.kind)
      .collect::<Vec<_>>(),
    vec![&OreqlDiagnosticKind::ExpectedToken {
      expected: "PLACING",
    }]
  );
}

#[test]
fn window_exclude_no_missing_others_emits_diagnostic() {
  let pool = OreqlStringPool::new(
    "SELECT SUM(a) OVER (ROWS BETWEEN UNBOUNDED PRECEDING AND CURRENT ROW EXCLUDE NO FOO)",
  );
  let mut ctx = ParserContext::new(&pool);
  TestBaseDialect::parse_statement(&mut ctx);
  assert!(
    ctx
      .diagnostics
      .iter()
      .any(|diag| diag.kind == OreqlDiagnosticKind::ExpectedToken { expected: "OTHERS" }),
    "expected ExpectedToken(OTHERS), got {:?}",
    ctx.diagnostics
  );
}

#[test]
fn window_unbounded_missing_direction_emits_diagnostic() {
  let pool = OreqlStringPool::new("SELECT SUM(a) OVER (ROWS UNBOUNDED)");
  let mut ctx = ParserContext::new(&pool);
  TestBaseDialect::parse_statement(&mut ctx);
  assert_eq!(
    ctx
      .diagnostics
      .iter()
      .map(|diag| &diag.kind)
      .collect::<Vec<_>>(),
    vec![&OreqlDiagnosticKind::ExpectedOneOf {
      expected: "PRECEDING or FOLLOWING",
    }]
  );
}

#[test]
fn empty_case_end_emits_diagnostic() {
  let pool = OreqlStringPool::new("SELECT CASE END");
  let mut ctx = ParserContext::new(&pool);
  TestBaseDialect::parse_statement(&mut ctx);
  assert_eq!(
    ctx
      .diagnostics
      .iter()
      .map(|diag| &diag.kind)
      .collect::<Vec<_>>(),
    vec![&OreqlDiagnosticKind::ExpectedToken { expected: "WHEN" }]
  );
}

#[test]
fn missing_semicolon_between_statements_recovers_next_statement() {
  let pool = OreqlStringPool::new("SELECT 1\nSELECT 2");
  let mut ctx = ParserContext::new(&pool);
  TestBaseDialect::parse_statement(&mut ctx);
  assert_eq!(
    ctx
      .diagnostics
      .iter()
      .map(|diag| &diag.kind)
      .collect::<Vec<_>>(),
    vec![&OreqlDiagnosticKind::ExpectedToken { expected: ";" }]
  );
  TestBaseDialect::parse_statement(&mut ctx);
  assert_eq!(ctx.diagnostics.len(), 1);
  assert_eq!(
    ctx.next_significant_kind::<TestBaseDialect>(),
    OreqlSyntaxKind::Eof
  );
}

#[test]
fn parenthesized_list_recovers_single_bad_item() {
  let pool = OreqlStringPool::new("CALL proc(1 bogus, 2)");
  let mut ctx = ParserContext::new(&pool);
  TestBaseDialect::parse_statement(&mut ctx);
  assert_eq!(
    ctx
      .diagnostics
      .iter()
      .map(|diag| &diag.kind)
      .collect::<Vec<_>>(),
    vec![&OreqlDiagnosticKind::UnexpectedToken]
  );
}
