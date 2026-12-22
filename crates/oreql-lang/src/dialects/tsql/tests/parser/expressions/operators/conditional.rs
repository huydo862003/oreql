use super::*;

/// IIF - T-SQL inline if (shorthand for CASE WHEN)
#[test]
fn tsql__operators__iif__should_parse() {
  assert_expression!(
    TsqlDialect,
    "IIF(salary > 50000, 'high', 'low')",
    r#"(CallExpression
  (Identifier "IIF")
  (LParen "(")
  (BinaryExpression
    (Identifier "salary")
    (Operator
      (Whitespace " ")
      (Gt ">"))
    (NumberLiteral
      (Whitespace " ")
      (Number "50000")))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'high'"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'low'"))
  (RParen ")"))"#
  );
}

/// NULLIF: returns NULL if args equal
#[test]
fn tsql__operators__nullif__should_parse() {
  assert_expression!(
    TsqlDialect,
    "NULLIF(dept_id, 0)",
    r#"(CallExpression
  (Identifier "NULLIF")
  (LParen "(")
  (Identifier "dept_id")
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "0"))
  (RParen ")"))"#
  );
}
