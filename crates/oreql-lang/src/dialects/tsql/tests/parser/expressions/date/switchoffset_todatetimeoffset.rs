use super::*;

#[test]
fn tsql__date__switchoffset__should_parse() {
  assert_expression!(
    TsqlDialect,
    "SWITCHOFFSET(col, '+05:30')",
    r#"(CallExpression
  (Identifier "SWITCHOFFSET")
  (LParen "(")
  (Identifier "col")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'+05:30'"))
  (RParen ")"))"#
  );
}
