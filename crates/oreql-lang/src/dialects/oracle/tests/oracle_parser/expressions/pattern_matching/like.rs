use super::*;

#[test]
fn oracle__like__basic__should_parse() {
  assert_expression!(
    OracleDialect,
    "name LIKE '%test%'",
    r#"(LikeExpression
  (Identifier "name")
  (Whitespace " ")
  (KeywordLike "LIKE")
  (StringLiteral
    (Whitespace " ")
    (String "'%test%'")))"#
  );
}
