use super::*;

#[test]
fn hive__expr__not_rlike__should_parse() {
  assert_expression!(
    HiveDialect,
    "a NOT RLIKE '[0-9]+'",
    r#"(RlikeExpression
  (Identifier "a")
  (Whitespace " ")
  (KeywordNot "NOT")
  (Whitespace " ")
  (KeywordRlike "RLIKE")
  (StringLiteral
    (Whitespace " ")
    (String "'[0-9]+'")))"#
  );
}
