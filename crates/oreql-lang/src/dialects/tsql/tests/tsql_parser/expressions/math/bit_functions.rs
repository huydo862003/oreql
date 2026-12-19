use super::*;

#[test]
fn tsql__expressions__get_bit__should_parse() {
  assert_expression!(
    TsqlDialect,
    "GET_BIT(flags, 2)",
    r#"(CallExpression
  (Identifier "GET_BIT")
  (LParen "(")
  (Identifier "flags")
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "2"))
  (RParen ")"))"#
  );
}

#[test]
fn tsql__expressions__set_bit__should_parse() {
  assert_expression!(
    TsqlDialect,
    "SET_BIT(flags, 2, 1)",
    r#"(CallExpression
  (Identifier "SET_BIT")
  (LParen "(")
  (Identifier "flags")
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "2"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "1"))
  (RParen ")"))"#
  );
}

#[test]
fn tsql__expressions__bit_count__should_parse() {
  assert_expression!(
    TsqlDialect,
    "BIT_COUNT(flags)",
    r#"(CallExpression
  (Identifier "BIT_COUNT")
  (LParen "(")
  (Identifier "flags")
  (RParen ")"))"#
  );
}
