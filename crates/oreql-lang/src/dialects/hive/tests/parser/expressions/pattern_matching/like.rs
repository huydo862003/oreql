use super::*;

#[test]
fn hive__like__basic__should_parse() {
  assert_expression!(
    HiveDialect,
    "name LIKE '%Smith%'",
    r#"(LikeExpression
  (Identifier "name")
  (Whitespace " ")
  (KeywordLike "LIKE")
  (StringLiteral
    (Whitespace " ")
    (String "'%Smith%'")))"#
  );
}
