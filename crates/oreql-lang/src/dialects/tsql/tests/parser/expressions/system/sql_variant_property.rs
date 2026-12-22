use super::*;

#[test]
fn tsql__system__sql_variant_property__should_parse() {
  assert_expression!(
    TsqlDialect,
    "SQL_VARIANT_PROPERTY(col, 'BaseType')",
    r#"(CallExpression
  (Identifier "SQL_VARIANT_PROPERTY")
  (LParen "(")
  (Identifier "col")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'BaseType'"))
  (RParen ")"))"#
  );
}
