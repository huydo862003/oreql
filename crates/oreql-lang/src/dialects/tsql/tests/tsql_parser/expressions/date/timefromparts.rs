use super::*;

#[test]
fn tsql__expressions__timefromparts__should_parse() {
  assert_expression!(
    TsqlDialect,
    "TIMEFROMPARTS(23, 39, 0, 0, 3)",
    r#"(CallExpression
  (Identifier "TIMEFROMPARTS")
  (LParen "(")
  (NumberLiteral
    (Number "23"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "39"))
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
