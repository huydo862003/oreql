use super::*;

#[test]
fn redshift__from_varbyte__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "FROM_VARBYTE(col, 'utf-8')",
    r#"(CallExpression
  (Identifier "FROM_VARBYTE")
  (LParen "(")
  (Identifier "col")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'utf-8'"))
  (RParen ")"))"#
  );
}

#[test]
fn redshift__to_varbyte__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "TO_VARBYTE('hello', 'utf-8')",
    r#"(CallExpression
  (Identifier "TO_VARBYTE")
  (LParen "(")
  (StringLiteral
    (String "'hello'"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'utf-8'"))
  (RParen ")"))"#
  );
}
