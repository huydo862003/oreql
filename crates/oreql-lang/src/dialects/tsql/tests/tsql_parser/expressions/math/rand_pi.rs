use super::*;

#[test]
fn tsql__expressions__rand__should_parse() {
  assert_expression!(
    TsqlDialect,
    "RAND(42)",
    r#"(CallExpression
  (Identifier "RAND")
  (LParen "(")
  (NumberLiteral
    (Number "42"))
  (RParen ")"))"#
  );
}

#[test]
fn tsql__expressions__pi__should_parse() {
  assert_expression!(
    TsqlDialect,
    "PI()",
    r#"(CallExpression
  (Identifier "PI")
  (LParen "(")
  (RParen ")"))"#
  );
}
