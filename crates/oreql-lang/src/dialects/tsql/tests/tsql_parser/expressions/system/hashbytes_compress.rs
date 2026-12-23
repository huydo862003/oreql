use super::*;

#[test]
fn tsql__hashbytes__basic__should_parse() {
  assert_expression!(
    TsqlDialect,
    "HASHBYTES('SHA2_256', payload)",
    r#"(CallExpression
  (Identifier "HASHBYTES")
  (LParen "(")
  (StringLiteral
    (String "'SHA2_256'"))
  (Comma ",")
  (Whitespace " ")
  (Identifier "payload")
  (RParen ")"))"#
  );
}

#[test]
fn tsql__compress__basic__should_parse() {
  assert_expression!(
    TsqlDialect,
    "COMPRESS(payload)",
    r#"(CallExpression
  (Identifier "COMPRESS")
  (LParen "(")
  (Identifier "payload")
  (RParen ")"))"#
  );
}
