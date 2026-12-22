use super::*;

#[test]
fn tsql__system__newsequentialid__should_parse() {
  assert_expression!(
    TsqlDialect,
    "NEWSEQUENTIALID()",
    r#"(CallExpression
  (Identifier "NEWSEQUENTIALID")
  (LParen "(")
  (RParen ")"))"#
  );
}
