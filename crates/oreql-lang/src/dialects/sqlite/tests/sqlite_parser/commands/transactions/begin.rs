use super::*;

/// BEGIN without transaction type starts a default transaction
#[test]
fn sqlite__begin_statement__without_transaction_type__should_parse() {
  assert_tree!(
    SqliteDialect,
    "BEGIN",
    r#"(BeginStatement
  (KeywordBegin "BEGIN"))"#
  );
}

/// BEGIN DEFERRED TRANSACTION starts a deferred transaction
#[test]
fn sqlite__begin_statement__with_deferred_transaction_type__should_parse() {
  assert_tree!(
    SqliteDialect,
    "BEGIN DEFERRED TRANSACTION",
    r#"(BeginStatement
  (KeywordBegin "BEGIN")
  (Whitespace " ")
  (KeywordDeferred "DEFERRED")
  (Whitespace " ")
  (KeywordTransaction "TRANSACTION"))"#
  );
}

/// BEGIN IMMEDIATE TRANSACTION starts an immediate transaction
#[test]
fn sqlite__begin_statement__with_immediate_transaction_type__should_parse() {
  assert_tree!(
    SqliteDialect,
    "BEGIN IMMEDIATE TRANSACTION",
    r#"(BeginStatement
  (KeywordBegin "BEGIN")
  (Whitespace " ")
  (KeywordImmediate "IMMEDIATE")
  (Whitespace " ")
  (KeywordTransaction "TRANSACTION"))"#
  );
}

/// BEGIN EXCLUSIVE TRANSACTION starts an exclusive transaction
#[test]
fn sqlite__begin_statement__with_exclusive_transaction_type__should_parse() {
  assert_tree!(
    SqliteDialect,
    "BEGIN EXCLUSIVE TRANSACTION",
    r#"(BeginStatement
  (KeywordBegin "BEGIN")
  (Whitespace " ")
  (KeywordExclusive "EXCLUSIVE")
  (Whitespace " ")
  (KeywordTransaction "TRANSACTION"))"#
  );
}
