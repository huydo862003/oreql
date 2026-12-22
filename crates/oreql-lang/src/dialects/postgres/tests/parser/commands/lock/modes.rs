use super::*;

#[test]
fn postgres__lock__in_access_share_mode__should_parse() {
  assert_tree!(
    PostgresDialect,
    "LOCK TABLE users IN ACCESS SHARE MODE",
    r#"(LockStatement
  (KeywordLock "LOCK")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "users")
  (LockModeClause
    (Whitespace " ")
    (KeywordIn "IN")
    (Whitespace " ")
    (KeywordAccess "ACCESS")
    (Whitespace " ")
    (KeywordShare "SHARE")
    (Whitespace " ")
    (KeywordMode "MODE")))"#
  );
}

#[test]
fn postgres__lock__in_share_update_exclusive_mode__should_parse() {
  assert_tree!(
    PostgresDialect,
    "LOCK TABLE users IN SHARE UPDATE EXCLUSIVE MODE",
    r#"(LockStatement
  (KeywordLock "LOCK")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "users")
  (LockModeClause
    (Whitespace " ")
    (KeywordIn "IN")
    (Whitespace " ")
    (KeywordShare "SHARE")
    (Whitespace " ")
    (KeywordUpdate "UPDATE")
    (Whitespace " ")
    (KeywordExclusive "EXCLUSIVE")
    (Whitespace " ")
    (KeywordMode "MODE")))"#
  );
}
