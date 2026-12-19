use super::*;

#[test]
fn tsql__expressions__parsename__should_parse() {
  assert_expression!(
    TsqlDialect,
    "PARSENAME('server.db.dbo.t', 1)",
    r#"(CallExpression
  (Identifier "PARSENAME")
  (LParen "(")
  (StringLiteral
    (String "'server.db.dbo.t'"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "1"))
  (RParen ")"))"#
  );
}
