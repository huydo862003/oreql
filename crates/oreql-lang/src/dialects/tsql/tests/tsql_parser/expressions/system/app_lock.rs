use super::*;

#[test]
fn tsql__expressions__applock_mode__should_parse() {
  assert_expression!(
    TsqlDialect,
    "APPLOCK_MODE('public', 'my_lock', 'Transaction')",
    r#"(CallExpression
  (Identifier "APPLOCK_MODE")
  (LParen "(")
  (StringLiteral
    (String "'public'"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'my_lock'"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'Transaction'"))
  (RParen ")"))"#
  );
}
