use super::*;

/// SQLite SIMILAR TO pattern match (SQLite extension inspired by PostgreSQL)
#[test]
fn sqlite__expressions__predicates__similar_to__should_parse() {
  assert_expression!(
    SqliteDialect,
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
