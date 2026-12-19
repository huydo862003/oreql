use super::*;

#[test]
fn tsql__expressions__datetimefromparts__should_parse() {
  assert_expression!(
    TsqlDialect,
    "DATETIMEFROMPARTS(2026, 12, 17, 23, 40, 0, 0)",
    r#"(CallExpression
  (Identifier "DATETIMEFROMPARTS")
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
    (Number "40"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "0"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "0"))
  (RParen ")"))"#
  );
}
