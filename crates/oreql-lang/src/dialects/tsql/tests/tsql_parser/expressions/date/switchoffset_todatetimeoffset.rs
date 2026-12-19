use super::*;

#[test]
fn tsql__expressions__switchoffset__should_parse() {
  assert_expression!(
    TsqlDialect,
    "SWITCHOFFSET(dt, '+07:00')",
    r#"(CallExpression
  (Identifier "SWITCHOFFSET")
  (LParen "(")
  (Identifier "dt")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'+07:00'"))
  (RParen ")"))"#
  );
}

#[test]
fn tsql__expressions__todatetimeoffset__should_parse() {
  assert_expression!(
    TsqlDialect,
    "TODATETIMEOFFSET(dt, '-05:00')",
    r#"(CallExpression
  (Identifier "TODATETIMEOFFSET")
  (LParen "(")
  (Identifier "dt")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'-05:00'"))
  (RParen ")"))"#
  );
}
