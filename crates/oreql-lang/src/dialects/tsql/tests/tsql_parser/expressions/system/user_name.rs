use super::*;

#[test]
fn tsql__user_name__basic__should_parse() {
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
fn tsql__current_user__basic__should_parse() {
  assert_expression!(
    TsqlDialect,
    "CURRENT_USER",
    r#"(CallExpression
  (KeywordCurrentUser "CURRENT_USER"))"#
  );
}
