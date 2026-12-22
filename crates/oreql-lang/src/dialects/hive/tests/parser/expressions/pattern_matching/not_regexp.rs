use super::*;

#[test]
fn hive__not_regexp__basic__should_parse() {
  assert_expression!(
    HiveDialect,
    "col NOT REGEXP '^[a-z]'",
    r#"(RlikeExpression
  (Identifier "col")
  (Whitespace " ")
  (KeywordNot "NOT")
  (Whitespace " ")
  (KeywordRegexp "REGEXP")
  (StringLiteral
    (Whitespace " ")
    (String "'^[a-z]'")))"#
  );
}
