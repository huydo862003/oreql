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
  (TableReference
    (Whitespace " ")
    (Identifier "users")))"#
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
  (TableReference
    (Whitespace " ")
    (Identifier "users"))
  (Comma ",")
  (TableReference
    (Whitespace " ")
    (Identifier "orders")))"#
  );
}
