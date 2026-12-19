use super::*;

#[test]
fn tsql__expressions__smalldatetimefromparts__should_parse() {
  assert_expression!(
    TsqlDialect,
    "SMALLDATETIMEFROMPARTS(2026, 12, 17, 23, 39)",
    r#"(CallExpression
  (Identifier "SMALLDATETIMEFROMPARTS")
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
    (Number "39"))
  (RParen ")"))"#
  );
}
