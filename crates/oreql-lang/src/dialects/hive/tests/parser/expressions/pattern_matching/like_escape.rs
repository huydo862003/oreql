use super::*;

#[test]
fn hive__like_escape__basic__should_parse() {
  assert_expression!(
    HiveDialect,
    "name LIKE '%!_%' ESCAPE '!'",
    r#"(LikeExpression
  (Identifier "name")
  (Whitespace " ")
  (KeywordLike "LIKE")
  (StringLiteral
    (Whitespace " ")
    (String "'%!_%'"))
  (Whitespace " ")
  (KeywordEscape "ESCAPE")
  (StringLiteral
    (Whitespace " ")
    (String "'!'")))"#
  );
}
