use super::*;

/// CURRENT_USER - ISO SQL F411 session context value function
#[test]
fn postgres__function_calls__current_user__should_parse() {
  assert_expression!(
    PostgresDialect,
    "CURRENT_USER",
    r#"(CallExpression
  (KeywordCurrentUser "CURRENT_USER"))"#
  );
}

/// SYSTEM_USER - ISO SQL F411 session context value function
#[test]
fn postgres__function_calls__system_user__should_parse() {
  assert_expression!(
    PostgresDialect,
    "SYSTEM_USER",
    r#"(Identifier "SYSTEM_USER")"#
  );
}
