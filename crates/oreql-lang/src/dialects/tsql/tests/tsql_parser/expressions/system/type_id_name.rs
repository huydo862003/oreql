use super::*;

#[test]
fn tsql__expressions__type_id__should_parse() {
  assert_expression!(
    TsqlDialect,
    "TYPE_ID('sys.varchar')",
    r#"(CallExpression
  (Identifier "TYPE_ID")
  (LParen "(")
  (StringLiteral
    (String "'sys.varchar'"))
  (RParen ")"))"#
  );
}

#[test]
fn tsql__expressions__type_name__should_parse() {
  assert_expression!(
    TsqlDialect,
    "TYPE_NAME(167)",
    r#"(CallExpression
  (Identifier "TYPE_NAME")
  (LParen "(")
  (NumberLiteral
    (Number "167"))
  (RParen ")"))"#
  );
}
