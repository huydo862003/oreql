use super::*;

#[test]
fn tsql__expressions__eomonth__should_parse() {
  assert_expression!(
    TsqlDialect,
    "EOMONTH(GETDATE(), 1)",
    r#"(CallExpression
  (Identifier "EOMONTH")
  (LParen "(")
  (CallExpression
    (Identifier "GETDATE")
    (LParen "(")
    (RParen ")"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "1"))
  (RParen ")"))"#
  );
}

#[test]
fn tsql__expressions__datefromparts__should_parse() {
  assert_expression!(
    TsqlDialect,
    "DATEFROMPARTS(2026, 12, 17)",
    r#"(CallExpression
  (Identifier "DATEFROMPARTS")
  (LParen "(")
  (NumberLiteral
    (Number "2026"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "12"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "17"))
  (RParen ")"))"#
  );
}
