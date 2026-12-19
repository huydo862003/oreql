use super::*;

#[test]
fn tsql__expressions__format__should_parse() {
  assert_expression!(
    TsqlDialect,
    "FORMAT(d, 'yyyy-MM-dd', 'en-US')",
    r#"(CallExpression
  (KeywordFormat "FORMAT")
  (LParen "(")
  (Identifier "d")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'yyyy-MM-dd'"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'en-US'"))
  (RParen ")"))"#
  );
}

#[test]
fn tsql__expressions__concat_ws__should_parse() {
  assert_expression!(
    TsqlDialect,
    "CONCAT_WS(',', a, b, c)",
    r#"(CallExpression
  (Identifier "CONCAT_WS")
  (LParen "(")
  (StringLiteral
    (String "','"))
  (Comma ",")
  (Whitespace " ")
  (Identifier "a")
  (Comma ",")
  (Whitespace " ")
  (Identifier "b")
  (Comma ",")
  (Whitespace " ")
  (Identifier "c")
  (RParen ")"))"#
  );
}
