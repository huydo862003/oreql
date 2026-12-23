use super::*;

/// IS NULL expression (SQL standard mandatory)
#[test]
fn base__is_predicate__is_null__should_parse() {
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
fn base__is_predicate__is_not_null__should_parse() {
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

/// IS UNKNOWN / IS NOT UNKNOWN expressions - ISO SQL F261
#[test]
fn base__is_predicate__is_unknown__should_parse() {
  assert_expression!(
    "x IS UNKNOWN",
    r#"(IsExpression
  (Identifier "x")
  (Whitespace " ")
  (KeywordIs "IS")
  (Whitespace " ")
  (KeywordUnknown "UNKNOWN"))"#
  );
  assert_expression!(
    "x IS NOT UNKNOWN",
    r#"(IsExpression
  (Identifier "x")
  (Whitespace " ")
  (KeywordIs "IS")
  (Whitespace " ")
  (KeywordNot "NOT")
  (Whitespace " ")
  (KeywordUnknown "UNKNOWN"))"#
  );
}

/// IS TRUE / IS FALSE expressions
#[test]
fn base__is_predicate__is_true_false__should_parse() {
  assert_expression!(
    "x IS TRUE",
    r#"(IsExpression
  (Identifier "x")
  (Whitespace " ")
  (KeywordIs "IS")
  (BooleanLiteral
    (Whitespace " ")
    (KeywordTrue "TRUE")))"#
  );
  assert_expression!(
    "x IS NOT FALSE",
    r#"(IsExpression
  (Identifier "x")
  (Whitespace " ")
  (KeywordIs "IS")
  (Whitespace " ")
  (KeywordNot "NOT")
  (BooleanLiteral
    (Whitespace " ")
    (KeywordFalse "FALSE")))"#
  );
}

/// IS NORMALIZED - ISO SQL E021-10 Unicode normalization predicate
#[test]
fn base__is_predicate__is_normalized__should_parse() {
  assert_expression!(
    "x IS NORMALIZED",
    r#"(IsExpression
  (Identifier "x")
  (Whitespace " ")
  (KeywordIs "IS")
  (Whitespace " ")
  (Identifier "NORMALIZED"))"#
  );
  assert_expression!(
    "x IS NOT NORMALIZED",
    r#"(IsExpression
  (Identifier "x")
  (Whitespace " ")
  (KeywordIs "IS")
  (Whitespace " ")
  (KeywordNot "NOT")
  (Whitespace " ")
  (Identifier "NORMALIZED"))"#
  );
}
