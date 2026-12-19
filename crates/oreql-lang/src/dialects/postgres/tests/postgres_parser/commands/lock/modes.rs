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
  (TableReference
    (Whitespace " ")
    (Identifier "users"))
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
fn postgres__lock__in_row_share_mode__should_parse() {
  assert_tree!(
    PostgresDialect,
    "LOCK TABLE users IN ROW SHARE MODE",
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
    (KeywordRow "ROW")
    (Whitespace " ")
    (KeywordShare "SHARE")
    (Whitespace " ")
    (KeywordMode "MODE")))"#
  );
}

#[test]
fn postgres__lock__in_row_exclusive_mode__should_parse() {
  assert_tree!(
    PostgresDialect,
    "LOCK TABLE users IN ROW EXCLUSIVE MODE",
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
    (KeywordRow "ROW")
    (Whitespace " ")
    (KeywordExclusive "EXCLUSIVE")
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
  (TableReference
    (Whitespace " ")
    (Identifier "users"))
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

#[test]
fn postgres__lock__in_share_mode__should_parse() {
  assert_tree!(
    PostgresDialect,
    "LOCK TABLE users IN SHARE MODE",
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
    (KeywordShare "SHARE")
    (Whitespace " ")
    (KeywordMode "MODE")))"#
  );
}

#[test]
fn postgres__lock__in_share_row_exclusive_mode__should_parse() {
  assert_tree!(
    PostgresDialect,
    "LOCK TABLE users IN SHARE ROW EXCLUSIVE MODE",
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
    (KeywordShare "SHARE")
    (Whitespace " ")
    (KeywordRow "ROW")
    (Whitespace " ")
    (KeywordExclusive "EXCLUSIVE")
    (Whitespace " ")
    (KeywordMode "MODE")))"#
  );
}

#[test]
fn postgres__lock__in_exclusive_mode__should_parse() {
  assert_tree!(
    PostgresDialect,
    "LOCK TABLE users IN EXCLUSIVE MODE",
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
    (KeywordExclusive "EXCLUSIVE")
    (Whitespace " ")
    (KeywordMode "MODE")))"#
  );
}

#[test]
fn postgres__lock__in_access_exclusive_mode__should_parse() {
  assert_tree!(
    PostgresDialect,
    "LOCK TABLE users IN ACCESS EXCLUSIVE MODE",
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
    (KeywordMode "MODE")))"#
  );
}
