use super::*;

use crate::types::OreqlDiagnosticKind;

/// Function call with arguments
#[test]
fn base__function_calls__function_call__should_parse() {
  assert_expression!(
    "coalesce(a, b, c)",
    r#"(CallExpression
  (Identifier "coalesce")
  (LParen "(")
  (Identifier "a")
  (Comma ",")
  (Whitespace " ")
  (Identifier "b")
  (Comma ",")
  (Whitespace " ")
  (Identifier "c")
  (RParen ")"))"#
  );
}

/// FILTER without WHERE emits a diagnostic
#[test]
fn base__function_calls__filter_missing_where__should_parse() {
  assert_expression!(
    "count(*) FILTER (1 + 2)",
    r#"(FilterExpression
  (CallExpression
    (Identifier "count")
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
fn base__function_calls__match_missing_against__should_parse() {
  assert_expression!(
    "MATCH(a)",
    r#"(MatchAgainstExpression
  (KeywordMatch "MATCH")
  (LParen "(")
  (Identifier "a")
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
