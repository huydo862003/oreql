use super::*;

#[test]
fn hive__map_literal__basic__should_parse() {
  assert_expression!(
    HiveDialect,
    "MAP('a', 1, 'b', 2)",
    r#"(MapExpression
  (KeywordMap "MAP")
  (LParen "(")
  (StringLiteral
    (String "'a'"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "1"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'b'"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "2"))
  (RParen ")"))"#
  );
}
