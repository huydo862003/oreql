use super::*;

/// Trino ILIKE case-insensitive pattern match
#[test]
fn trino__expr__predicates__ilike__should_parse() {
  assert_expression!(
    TrinoDialect,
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
