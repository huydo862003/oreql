use super::*;

#[test]
fn tsql__expressions__user_name__should_parse() {
  assert_expression!(
    TsqlDialect,
    "USER_NAME()",
    r#"(CallExpression
  (Identifier "USER_NAME")
  (LParen "(")
  (RParen ")"))"#
  );
}

#[test]
fn tsql__expressions__current_user__should_parse() {
  assert_expression!(
    TsqlDialect,
    "CURRENT_USER",
    r#"(CallExpression
  (KeywordCurrentUser "CURRENT_USER"))"#
  );
}
