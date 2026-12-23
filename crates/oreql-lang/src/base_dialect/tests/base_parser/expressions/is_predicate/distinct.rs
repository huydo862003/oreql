use super::*;

use crate::types::OreqlDiagnosticKind;

/// IS DISTINCT FROM expression (SQL standard F261)
#[test]
fn base__is_predicate__is_distinct_from__should_parse() {
  assert_expression!(
    "a IS DISTINCT FROM b",
    r#"(IsExpression
  (Identifier "a")
  (Whitespace " ")
  (KeywordIs "IS")
  (Whitespace " ")
  (KeywordDistinct "DISTINCT")
  (Whitespace " ")
  (KeywordFrom "FROM")
  (Whitespace " ")
  (Identifier "b"))"#
  );
}

/// IS NOT DISTINCT FROM expression
#[test]
fn base__is_predicate__is_not_distinct_from__should_parse() {
  assert_expression!(
    "a IS NOT DISTINCT FROM b",
    r#"(IsExpression
  (Identifier "a")
  (Whitespace " ")
  (KeywordIs "IS")
  (Whitespace " ")
  (KeywordNot "NOT")
  (Whitespace " ")
  (KeywordDistinct "DISTINCT")
  (Whitespace " ")
  (KeywordFrom "FROM")
  (Whitespace " ")
  (Identifier "b"))"#
  );
}

/// IS DISTINCT without FROM emits a diagnostic
#[test]
fn base__is_predicate__is_distinct_missing_from__should_parse() {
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
