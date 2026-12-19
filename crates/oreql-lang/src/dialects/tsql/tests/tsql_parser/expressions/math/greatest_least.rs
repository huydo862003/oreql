use super::*;

#[test]
fn tsql__expressions__greatest__should_parse() {
  assert_expression!(
    TsqlDialect,
    "GREATEST(a, b, c)",
    r#"(CallExpression
  (Identifier "GREATEST")
  (LParen "(")
  (Identifier "a")
  (Comma ",")
  (Whitespace " ")
  (Identifier "b")
  (Comma ",")
  (Whitespace " ")
  (Identifier "c")
  (RParen ")"))"#
  );
}

#[test]
fn tsql__expressions__least__should_parse() {
  assert_expression!(
    TsqlDialect,
    "LEAST(a, b, c)",
    r#"(CallExpression
  (Identifier "LEAST")
  (LParen "(")
  (Identifier "a")
  (Comma ",")
  (Whitespace " ")
  (Identifier "b")
  (Comma ",")
  (Whitespace " ")
  (Identifier "c")
  (RParen ")"))"#
  );
}
