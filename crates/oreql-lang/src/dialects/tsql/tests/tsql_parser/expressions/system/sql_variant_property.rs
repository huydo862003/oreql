use super::*;

#[test]
fn tsql__expressions__sql_variant_property__should_parse() {
  assert_expression!(
    TsqlDialect,
    "SQL_VARIANT_PROPERTY(val, 'BaseType')",
    r#"(CallExpression
  (Identifier "SQL_VARIANT_PROPERTY")
  (LParen "(")
  (Identifier "val")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'BaseType'"))
  (RParen ")"))"#
  );
}

#[test]
fn tsql__expressions__datalength__should_parse() {
  assert_expression!(
    TsqlDialect,
    "DATALENGTH(val)",
    r#"(CallExpression
  (Identifier "DATALENGTH")
  (LParen "(")
  (Identifier "val")
  (RParen ")"))"#
  );
}
