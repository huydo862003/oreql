use super::*;

/// SIMILAR TO pattern match - uses a combined KeywordSimilarTo token
#[test]
fn postgres__similar_to__basic__should_parse() {
  assert_expression!(
    PostgresDialect,
    "name SIMILAR TO '%smith%'",
    r#"(SimilarToExpression
  (Identifier "name")
  (Whitespace " ")
  (KeywordSimilarTo "SIMILAR TO")
  (StringLiteral
    (Whitespace " ")
    (String "'%smith%'")))"#
  );
}

/// NOT SIMILAR TO negated pattern match - uses a combined KeywordSimilarTo token
#[test]
fn postgres__similar_to__negated__should_parse() {
  assert_expression!(
    PostgresDialect,
    "name NOT SIMILAR TO '%smith%'",
    r#"(SimilarToExpression
  (Identifier "name")
  (Whitespace " ")
  (KeywordNot "NOT")
  (Whitespace " ")
  (KeywordSimilarTo "SIMILAR TO")
  (StringLiteral
    (Whitespace " ")
    (String "'%smith%'")))"#
  );
}

/// SIMILAR TO with alternation pattern
#[test]
fn postgres__similar_to__alternation_pattern__should_parse() {
  assert_expression!(
    PostgresDialect,
    "name SIMILAR TO '(foo|bar)%'",
    r#"(SimilarToExpression
  (Identifier "name")
  (Whitespace " ")
  (KeywordSimilarTo "SIMILAR TO")
  (StringLiteral
    (Whitespace " ")
    (String "'(foo|bar)%'")))"#
  );
}
