use super::*;

#[test]
fn tsql__expressions__rand__should_parse() {
  assert_expression!(
    TsqlDialect,
    "RAND(42)",
    r#"(FunctionCall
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
    r#"(FunctionCall
  (Identifier "PI")
  (LParen "(")
  (RParen ")"))"#
  );
}
