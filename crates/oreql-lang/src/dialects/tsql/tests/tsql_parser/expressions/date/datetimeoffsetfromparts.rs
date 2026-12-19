use super::*;

#[test]
fn tsql__expressions__datetimeoffsetfromparts__should_parse() {
  assert_expression!(
    TsqlDialect,
    "DATETIMEOFFSETFROMPARTS(2026, 12, 17, 23, 41, 0, 0, 7, 0, 3)",
    r#"(CallExpression
  (Identifier "DATETIMEOFFSETFROMPARTS")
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
    (Number "41"))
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
    (Number "7"))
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
