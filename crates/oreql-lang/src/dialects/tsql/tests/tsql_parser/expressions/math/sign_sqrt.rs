use super::*;

#[test]
fn tsql__expressions__sign__should_parse() {
  assert_expression!(
    TsqlDialect,
    "SIGN(val)",
    r#"(FunctionCall
  (Identifier "SIGN")
  (LParen "(")
  (Identifier "val")
  (RParen ")"))"#
  );
}

#[test]
fn tsql__expressions__sqrt__should_parse() {
  assert_expression!(
    TsqlDialect,
    "SQRT(val)",
    r#"(FunctionCall
  (Identifier "SQRT")
  (LParen "(")
  (Identifier "val")
  (RParen ")"))"#
  );
}
