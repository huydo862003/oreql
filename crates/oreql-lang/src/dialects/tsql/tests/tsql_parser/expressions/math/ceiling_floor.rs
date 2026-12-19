use super::*;

#[test]
fn tsql__expressions__ceiling__should_parse() {
  assert_expression!(
    TsqlDialect,
    "CEILING(val)",
    r#"(CallExpression
  (Identifier "CEILING")
  (LParen "(")
  (Identifier "val")
  (RParen ")"))"#
  );
}

#[test]
fn tsql__expressions__floor__should_parse() {
  assert_expression!(
    TsqlDialect,
    "FLOOR(val)",
    r#"(CallExpression
  (Identifier "FLOOR")
  (LParen "(")
  (Identifier "val")
  (RParen ")"))"#
  );
}
