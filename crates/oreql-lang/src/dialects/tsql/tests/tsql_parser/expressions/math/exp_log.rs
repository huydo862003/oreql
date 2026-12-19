use super::*;

#[test]
fn tsql__expressions__exp__should_parse() {
  assert_expression!(
    TsqlDialect,
    "EXP(1)",
    r#"(CallExpression
  (Identifier "EXP")
  (LParen "(")
  (NumberLiteral
    (Number "1"))
  (RParen ")"))"#
  );
}

#[test]
fn tsql__expressions__log_base__should_parse() {
  assert_expression!(
    TsqlDialect,
    "LOG(10, 2)",
    r#"(CallExpression
  (Identifier "LOG")
  (LParen "(")
  (NumberLiteral
    (Number "10"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "2"))
  (RParen ")"))"#
  );
}

#[test]
fn tsql__expressions__log10__should_parse() {
  assert_expression!(
    TsqlDialect,
    "LOG10(100)",
    r#"(CallExpression
  (Identifier "LOG10")
  (LParen "(")
  (NumberLiteral
    (Number "100"))
  (RParen ")"))"#
  );
}
