use super::*;

#[test]
fn redshift__is_null__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "col IS NULL",
    r#"(IsExpression
  (Identifier "col")
  (Whitespace " ")
  (KeywordIs "IS")
  (NullLiteral
    (Whitespace " ")
    (KeywordNull "NULL")))"#
  );
}

#[test]
fn redshift__is_not_null__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "col IS NOT NULL",
    r#"(IsExpression
  (Identifier "col")
  (Whitespace " ")
  (KeywordIs "IS")
  (Whitespace " ")
  (KeywordNot "NOT")
  (NullLiteral
    (Whitespace " ")
    (KeywordNull "NULL")))"#
  );
}

#[test]
fn redshift__is_true__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "col IS TRUE",
    r#"(IsExpression
  (Identifier "col")
  (Whitespace " ")
  (KeywordIs "IS")
  (BooleanLiteral
    (Whitespace " ")
    (KeywordTrue "TRUE")))"#
  );
}

#[test]
fn redshift__is_false__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "col IS FALSE",
    r#"(IsExpression
  (Identifier "col")
  (Whitespace " ")
  (KeywordIs "IS")
  (BooleanLiteral
    (Whitespace " ")
    (KeywordFalse "FALSE")))"#
  );
}

#[test]
fn redshift__is_unknown__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "col IS UNKNOWN",
    r#"(IsExpression
  (Identifier "col")
  (Whitespace " ")
  (KeywordIs "IS")
  (Whitespace " ")
  (KeywordUnknown "UNKNOWN"))"#
  );
}

#[test]
fn redshift__is_distinct_from__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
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

#[test]
fn redshift__is_not_distinct_from__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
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
