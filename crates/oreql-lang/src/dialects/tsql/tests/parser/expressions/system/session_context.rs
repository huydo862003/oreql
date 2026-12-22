use super::*;

#[test]
fn tsql__system__session_context__should_parse() {
  assert_expression!(
    TsqlDialect,
    "SESSION_CONTEXT(N'user_id')",
    r#"(CallExpression
  (Identifier "SESSION_CONTEXT")
  (LParen "(")
  (StringLiteral
    (NationalString "N'user_id'"))
  (RParen ")"))"#
  );
}
