use super::*;

#[test]
fn tsql__stddev__basic__should_parse() {
  assert_expression!(
    TsqlDialect,
    "STDDEV(salary)",
    r#"(CallExpression
  (Identifier "STDDEV")
  (LParen "(")
  (Identifier "salary")
  (RParen ")"))"#
  );
}

#[test]
fn tsql__variance__basic__should_parse() {
  assert_expression!(
    TsqlDialect,
    "VARIANCE(salary)",
    r#"(CallExpression
  (Identifier "VARIANCE")
  (LParen "(")
  (Identifier "salary")
  (RParen ")"))"#
  );
}

#[test]
fn tsql__bit_and__basic__should_parse() {
  assert_expression!(
    TsqlDialect,
    "BIT_AND(flags)",
    r#"(CallExpression
  (Identifier "BIT_AND")
  (LParen "(")
  (Identifier "flags")
  (RParen ")"))"#
  );
}

#[test]
fn tsql__bit_or__basic__should_parse() {
  assert_expression!(
    TsqlDialect,
    "BIT_OR(flags)",
    r#"(CallExpression
  (Identifier "BIT_OR")
  (LParen "(")
  (Identifier "flags")
  (RParen ")"))"#
  );
}
