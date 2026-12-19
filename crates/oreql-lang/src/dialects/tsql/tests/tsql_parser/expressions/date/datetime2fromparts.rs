use super::*;

#[test]
fn tsql__expressions__datetime2fromparts__should_parse() {
  assert_expression!(
    TsqlDialect,
    "DATETIME2FROMPARTS(2026, 12, 17, 23, 38, 0, 0, 3)",
    r#"(CallExpression
  (Identifier "DATETIME2FROMPARTS")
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
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "23"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "38"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "0"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "0"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "3"))
  (RParen ")"))"#
  );
}
