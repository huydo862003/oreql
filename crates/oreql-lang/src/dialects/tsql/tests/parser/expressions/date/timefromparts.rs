use super::*;

#[test]
fn tsql__date__timefromparts__should_parse() {
  assert_expression!(
    TsqlDialect,
    "TIMEFROMPARTS(10, 30, 0, 0, 0)",
    r#"(CallExpression
  (Identifier "TIMEFROMPARTS")
  (LParen "(")
  (NumberLiteral
    (Number "10"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "30"))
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
