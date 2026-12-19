use super::*;

#[test]
fn tsql__expressions__session_context__should_parse() {
  assert_expression!(
    TsqlDialect,
    "SESSION_CONTEXT(N'user_id')",
    r#"(FunctionCall
  (Identifier "SESSION_CONTEXT")
  (LParen "(")
  (StringLiteral
    (String "N'user_id'"))
  (RParen ")"))"#
  );
}

#[test]
fn tsql__expressions__host_name__should_parse() {
  assert_expression!(
    TsqlDialect,
    "HOST_NAME()",
    r#"(FunctionCall
  (Identifier "HOST_NAME")
  (LParen "(")
  (RParen ")"))"#
  );
}
