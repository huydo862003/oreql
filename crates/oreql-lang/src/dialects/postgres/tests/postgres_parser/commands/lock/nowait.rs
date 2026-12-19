use super::*;

#[test]
fn postgres__lock__with_nowait__should_parse() {
  assert_tree!(
    PostgresDialect,
    "LOCK TABLE users NOWAIT",
    r#"(LockStatement
  (KeywordLock "LOCK")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "users"))
  (Whitespace " ")
  (KeywordNowait "NOWAIT"))"#
  );
}

#[test]
fn postgres__lock__in_access_exclusive_mode_nowait__should_parse() {
  assert_tree!(
    PostgresDialect,
    "LOCK TABLE users IN ACCESS EXCLUSIVE MODE NOWAIT",
    r#"(LockStatement
  (KeywordLock "LOCK")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "users"))
  (LockModeClause
    (Whitespace " ")
    (KeywordIn "IN")
    (Whitespace " ")
    (KeywordAccess "ACCESS")
    (Whitespace " ")
    (KeywordExclusive "EXCLUSIVE")
    (Whitespace " ")
    (KeywordMode "MODE"))
  (Whitespace " ")
  (KeywordNowait "NOWAIT"))"#
  );
}
