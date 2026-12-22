use super::*;

#[test]
fn base__lock__in_mode__should_parse() {
  assert_tree!(
    "LOCK TABLE users IN EXCLUSIVE MODE",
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
    (KeywordExclusive "EXCLUSIVE")
    (Whitespace " ")
    (KeywordMode "MODE")))"#
  );
}

#[test]
fn base__lock__in_mode_nowait__should_parse() {
  assert_tree!(
    "LOCK TABLE users IN SHARE MODE NOWAIT",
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
    (KeywordMode "MODE"))
  (Whitespace " ")
  (KeywordNowait "NOWAIT"))"#
  );
}

#[test]
fn base__lock__with_table__should_parse() {
  assert_tree!(
    "LOCK TABLE users",
    r#"(LockStatement
  (KeywordLock "LOCK")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "users"))"#
  );
}
