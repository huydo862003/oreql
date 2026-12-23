use super::*;

#[test]
fn tsql__switchoffset__basic__should_parse() {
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
fn tsql__todatetimeoffset__basic__should_parse() {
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
