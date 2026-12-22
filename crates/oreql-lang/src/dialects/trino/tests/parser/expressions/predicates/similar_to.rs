use super::*;

/// SIMILAR TO predicate in Trino
#[test]
fn trino__expr__similar_to__should_parse() {
  assert_expression!(
    TrinoDialect,
    "col SIMILAR TO 'pattern'",
    r#"(SimilarToExpression
  (Identifier "col")
  (Whitespace " ")
  (KeywordSimilarTo "SIMILAR TO")
  (StringLiteral
    (Whitespace " ")
    (String "'pattern'")))"#
  );
}
