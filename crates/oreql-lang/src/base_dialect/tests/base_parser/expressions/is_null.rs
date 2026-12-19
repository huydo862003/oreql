use super::*;

use crate::types::OreqlDiagnosticKind;

/// IS NULL expression
#[test]
fn base__is_null__is_null_expression__should_parse() {
  assert_expression!(
    "x IS NULL",
    r#"(IsExpression
  (Identifier "x")
  (Whitespace " ")
  (KeywordIs "IS")
  (NullLiteral
    (Whitespace " ")
    (KeywordNull "NULL")))"#
  );
}

/// IS NOT NULL expression
#[test]
fn base__is_null__is_not_null_expression__should_parse() {
  assert_expression!(
    "x IS NOT NULL",
    r#"(IsExpression
  (Identifier "x")
  (Whitespace " ")
  (KeywordIs "IS")
  (Whitespace " ")
  (KeywordNot "NOT")
  (NullLiteral
    (Whitespace " ")
    (KeywordNull "NULL")))"#
  );
}

/// IS DISTINCT without FROM emits a diagnostic
#[test]
fn base__is_null__is_distinct_missing_from__should_parse() {
  assert_expression!(
    "x IS DISTINCT 1",
    r#"(IsExpression
  (Identifier "x")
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
