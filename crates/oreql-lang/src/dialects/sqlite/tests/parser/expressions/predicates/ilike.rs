use super::*;

/// SQLite ILIKE case-insensitive pattern match (SQLite extension)
#[test]
fn sqlite__expressions__predicates__ilike__should_parse() {
  assert_expression!(
    SqliteDialect,
    "name ILIKE '%smith%'",
    r#"(IlikeExpression
  (Identifier "name")
  (Whitespace " ")
  (KeywordIlike "ILIKE")
  (StringLiteral
    (Whitespace " ")
    (String "'%smith%'")))"#
  );
}
