use super::*;

#[test]
fn redshift__current_user__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "CURRENT_USER",
    r#"(CallExpression
  (KeywordCurrentUser "CURRENT_USER"))"#
  );
}

#[test]
fn redshift__session_user__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "SESSION_USER",
    r#"(CallExpression
  (KeywordSessionUser "SESSION_USER"))"#
  );
}

#[test]
fn redshift__user__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "USER",
    r#"(KeywordUser "USER")"#
  );
}
