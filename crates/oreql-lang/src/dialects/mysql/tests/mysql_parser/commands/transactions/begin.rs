use super::*;

/// BEGIN without transaction type starts a default transaction
#[test]
fn mysql__begin_statement__without_transaction_type__should_parse() {
  assert_tree!(
    MysqlDialect,
    "BEGIN",
    r#"(BeginStatement
  (KeywordBegin "BEGIN"))"#
  );
}

/// START TRANSACTION
#[test]
fn mysql__transaction__start__should_parse() {
  assert_tree!(
    MysqlDialect,
    "START TRANSACTION",
    r#"(BeginStatement
  (KeywordStart "START")
  (Whitespace " ")
  (KeywordTransaction "TRANSACTION"))"#
  );
}

/// BEGIN TRANSACTION starts a transaction with optional keyword
#[test]
fn mysql__begin_statement__with_transaction_keyword__should_parse() {
  assert_tree!(
    MysqlDialect,
    "BEGIN TRANSACTION",
    r#"(BeginStatement
  (KeywordBegin "BEGIN")
  (Whitespace " ")
  (KeywordTransaction "TRANSACTION"))"#
  );
}
