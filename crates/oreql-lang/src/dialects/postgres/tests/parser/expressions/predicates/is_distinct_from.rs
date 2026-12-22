use super::*;

#[test]
fn postgres__expr__is_distinct_from_predicate__should_parse() {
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

#[test]
fn postgres__is_distinct_from__null__should_parse() {
  assert_expression!(
    PostgresDialect,
    "a IS DISTINCT FROM NULL",
    r#"(IsExpression
  (Identifier "a")
  (Whitespace " ")
  (KeywordIs "IS")
  (Whitespace " ")
  (KeywordDistinct "DISTINCT")
  (Whitespace " ")
  (KeywordFrom "FROM")
  (NullLiteral
    (Whitespace " ")
    (KeywordNull "NULL")))"#
  );
}
