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
