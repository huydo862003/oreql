use super::*;

#[test]
fn tsql__tan__basic__should_parse() {
  assert_expression!(
    TsqlDialect,
    "TAN(x)",
    r#"(CallExpression
  (Identifier "TAN")
  (LParen "(")
  (Identifier "x")
  (RParen ")"))"#
  );
}

#[test]
fn tsql__atan__basic__should_parse() {
  assert_expression!(
    TsqlDialect,
    "ATAN(x)",
    r#"(CallExpression
  (Identifier "ATAN")
  (LParen "(")
  (Identifier "x")
  (RParen ")"))"#
  );
}

#[test]
fn tsql__atn2__basic__should_parse() {
  assert_expression!(
    TsqlDialect,
    "ATN2(y, x)",
    r#"(CallExpression
  (Identifier "ATN2")
  (LParen "(")
  (Identifier "y")
  (Comma ",")
  (Whitespace " ")
  (Identifier "x")
  (RParen ")"))"#
  );
}
