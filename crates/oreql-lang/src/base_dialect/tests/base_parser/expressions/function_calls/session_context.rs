use super::*;

/// CURRENT_USER - ISO SQL F411 session context value function
#[test]
fn base__function_calls__current_user__should_parse() {
  assert_expression!(
    "CURRENT_USER",
    r#"(CallExpression
  (KeywordCurrentUser "CURRENT_USER"))"#
  );
}

/// CURRENT_ROLE - ISO SQL session context value function
#[test]
fn base__function_calls__current_role__should_parse() {
  assert_expression!(
    "CURRENT_ROLE",
    r#"(CallExpression
  (KeywordCurrentRole "CURRENT_ROLE"))"#
  );
}

/// SESSION_USER - ISO SQL F411 session context value function
#[test]
fn base__function_calls__session_user__should_parse() {
  assert_expression!(
    "SESSION_USER",
    r#"(CallExpression
  (KeywordSessionUser "SESSION_USER"))"#
  );
}

/// CURRENT_SCHEMA - ISO SQL session context value function
#[test]
fn base__function_calls__current_schema__should_parse() {
  assert_expression!(
    "CURRENT_SCHEMA",
    r#"(CallExpression
  (KeywordCurrentSchema "CURRENT_SCHEMA"))"#
  );
}

/// CURRENT_CATALOG - ISO SQL session context value function
#[test]
fn base__function_calls__current_catalog__should_parse() {
  assert_expression!(
    "CURRENT_CATALOG",
    r#"(CallExpression
  (KeywordCurrentCatalog "CURRENT_CATALOG"))"#
  );
}

/// SYSTEM_USER - ISO SQL F411 session context value function
#[test]
fn base__function_calls__system_user__should_parse() {
  assert_expression!(
    "SYSTEM_USER",
    r#"(CallExpression
  (KeywordSystemUser "SYSTEM_USER"))"#
  );
}
