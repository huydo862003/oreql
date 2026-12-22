use super::*;

#[test]
fn postgres__lock__table__should_parse() {
  assert_tree!(
    PostgresDialect,
    "LOCK TABLE users",
    r#"(LockStatement
  (KeywordLock "LOCK")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "users"))"#
  );
}

#[test]
fn postgres__lock__multiple_tables__should_parse() {
  assert_tree!(
    PostgresDialect,
    "LOCK TABLE users, orders",
    r#"(LockStatement
  (KeywordLock "LOCK")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "users")
  (Comma ",")
  (Whitespace " ")
  (Identifier "orders"))"#
  );
}

#[test]
fn postgres__lock__multi_table__should_parse() {
  assert_tree!(
    PostgresDialect,
    "LOCK TABLE t1, t2 IN EXCLUSIVE MODE",
    r#"(LockStatement
  (KeywordLock "LOCK")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t1")
  (Comma ",")
  (Whitespace " ")
  (Identifier "t2")
  (LockModeClause
    (Whitespace " ")
    (KeywordIn "IN")
    (Whitespace " ")
    (KeywordExclusive "EXCLUSIVE")
    (Whitespace " ")
    (KeywordMode "MODE")))"#
  );
}
