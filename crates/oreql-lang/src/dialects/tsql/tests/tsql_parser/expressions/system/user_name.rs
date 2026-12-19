use super::*;

#[test]
fn tsql__expressions__user_name__should_parse() {
  assert_expression!(
    TsqlDialect,
    "USER_NAME()",
    r#"(FunctionCall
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
    r#"(FunctionCall
  (KeywordCurrentUser "CURRENT_USER"))"#
  );
}
