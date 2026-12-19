use super::*;

/// TO_DATE - Oracle date conversion
#[test]
fn oracle__functions__to_date__should_parse() {
  assert_expression!(
    OracleDialect,
    "TO_DATE('2024-01-01', 'YYYY-MM-DD')",
    r#"(CallExpression
  (Identifier "TO_DATE")
  (LParen "(")
  (StringLiteral
    (String "'2024-01-01'"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'YYYY-MM-DD'"))
  (RParen ")"))"#
  );
}

/// TO_CHAR - Oracle string conversion
#[test]
fn oracle__functions__to_char__should_parse() {
  assert_expression!(
    OracleDialect,
    "TO_CHAR(SYSDATE, 'YYYY-MM-DD')",
    r#"(CallExpression
  (Identifier "TO_CHAR")
  (LParen "(")
  (Identifier "SYSDATE")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'YYYY-MM-DD'"))
  (RParen ")"))"#
  );
}

/// TRUNC - Oracle truncate date/number
#[test]
fn oracle__functions__trunc__should_parse() {
  assert_expression!(
    OracleDialect,
    "TRUNC(SYSDATE)",
    r#"(CallExpression
  (Identifier "TRUNC")
  (LParen "(")
  (Identifier "SYSDATE")
  (RParen ")"))"#
  );
}
