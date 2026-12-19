use super::*;

#[test]
fn tsql__expressions__system_variables__should_parse() {
  assert_expression!(
    TsqlDialect,
    "@@TRANCOUNT + @@ERROR",
    r#"(BinaryExpression
  (PositionalParameter
    (Parameter "@@TRANCOUNT"))
  (Operator
    (Whitespace " ")
    (Plus "+"))
  (PositionalParameter
    (Whitespace " ")
    (Parameter "@@ERROR")))"#
  );
}

#[test]
fn tsql__expressions__object_id__should_parse() {
  assert_expression!(
    TsqlDialect,
    "OBJECT_ID('dbo.t', 'U')",
    r#"(CallExpression
  (Identifier "OBJECT_ID")
  (LParen "(")
  (StringLiteral
    (String "'dbo.t'"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'U'"))
  (RParen ")"))"#
  );
}
