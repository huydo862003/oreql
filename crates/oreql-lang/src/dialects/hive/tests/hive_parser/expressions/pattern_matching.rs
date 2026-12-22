use super::*;

#[test]
fn hive__not_rlike__should_parse() {
  assert_expression!(
    HiveDialect,
    "col NOT RLIKE '^[0-9]+'",
    r#"(RlikeExpression
  (Identifier "col")
  (Whitespace " ")
  (KeywordNot "NOT")
  (Whitespace " ")
  (KeywordRlike "RLIKE")
  (StringLiteral
    (Whitespace " ")
    (String "'^[0-9]+'")))"#
  );
}

#[test]
fn hive__not_regexp__should_parse() {
  assert_expression!(
    HiveDialect,
    "col NOT REGEXP '^[a-z]'",
    r#"(RlikeExpression
  (Identifier "col")
  (Whitespace " ")
  (KeywordNot "NOT")
  (Whitespace " ")
  (KeywordRlike "REGEXP")
  (StringLiteral
    (Whitespace " ")
    (String "'^[a-z]'")))"#
  );
}
