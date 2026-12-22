use super::*;

#[test]
fn tsql__date__datetime2fromparts__should_parse() {
  assert_expression!(
    TsqlDialect,
    "DATETIME2FROMPARTS(2024, 1, 1, 0, 0, 0, 0, 0)",
    r#"(CallExpression
  (Identifier "DATETIME2FROMPARTS")
  (LParen "(")
  (NumberLiteral
    (Number "2024"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "1"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "1"))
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
    (Number "0"))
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
