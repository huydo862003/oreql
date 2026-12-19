use super::*;

/// BEGIN statement
#[test]
fn postgres__transactions__begin__should_parse() {
  assert_tree!(
    PostgresDialect,
    "BEGIN",
    r#"(BeginStatement
  (KeywordBegin "BEGIN"))"#
  );
}

/// BEGIN TRANSACTION statement
#[test]
fn postgres__transactions__begin_transaction__should_parse() {
  assert_tree!(
    PostgresDialect,
    "BEGIN TRANSACTION",
    r#"(BeginStatement
  (KeywordBegin "BEGIN")
  (Whitespace " ")
  (KeywordTransaction "TRANSACTION"))"#
  );
}

/// BEGIN WORK statement
#[test]
fn postgres__transactions__begin_work__should_parse() {
  assert_tree!(
    PostgresDialect,
    "BEGIN WORK",
    r#"(BeginStatement
  (KeywordBegin "BEGIN")
  (Whitespace " ")
  (KeywordWork "WORK"))"#
  );
}
