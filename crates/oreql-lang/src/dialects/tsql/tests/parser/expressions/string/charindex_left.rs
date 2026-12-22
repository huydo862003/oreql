use super::*;

#[test]
fn tsql__string__charindex__should_parse() {
  assert_expression!(
    TsqlDialect,
    "CHARINDEX('x', col)",
    r#"(CallExpression
  (Identifier "CHARINDEX")
  (LParen "(")
  (StringLiteral
    (String "'x'"))
  (Comma ",")
  (Whitespace " ")
  (Identifier "col")
  (RParen ")"))"#
  );
}
