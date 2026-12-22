use super::*;

#[test]
fn tsql__current_user__basic__should_parse() {
  assert_expression!(
    TsqlDialect,
    "CURRENT_USER",
    r#"(CallExpression
  (KeywordCurrentUser "CURRENT_USER"))"#
  );
}
