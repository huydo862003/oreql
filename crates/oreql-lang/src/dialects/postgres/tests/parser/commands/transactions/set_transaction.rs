use super::*;

/// START TRANSACTION - ISO SQL T241: equivalent to BEGIN TRANSACTION
#[test]
fn postgres__transactions__start_transaction__should_parse() {
  assert_tree!(
    PostgresDialect,
    "START TRANSACTION",
    r#"(BeginStatement
  (KeywordStart "START")
  (Whitespace " ")
  (KeywordTransaction "TRANSACTION"))"#
  );
}

/// SET TRANSACTION ISOLATION LEVEL SERIALIZABLE - ISO SQL F111
#[test]
fn postgres__transactions__set_transaction_isolation_serializable__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SET TRANSACTION ISOLATION LEVEL SERIALIZABLE",
    r#"(SetStatement
  (KeywordSet "SET")
  (Whitespace " ")
  (KeywordTransaction "TRANSACTION")
  (Whitespace " ")
  (Identifier "ISOLATION")
  (Whitespace " ")
  (KeywordLevel "LEVEL")
  (Whitespace " ")
  (Identifier "SERIALIZABLE"))"#
  );
}

/// SET TRANSACTION ISOLATION LEVEL READ COMMITTED - ISO SQL F111
#[test]
fn postgres__transactions__set_transaction_isolation_read_committed__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SET TRANSACTION ISOLATION LEVEL READ COMMITTED",
    r#"(SetStatement
  (KeywordSet "SET")
  (Whitespace " ")
  (KeywordTransaction "TRANSACTION")
  (Whitespace " ")
  (Identifier "ISOLATION")
  (Whitespace " ")
  (KeywordLevel "LEVEL")
  (Whitespace " ")
  (Identifier "READ")
  (Whitespace " ")
  (Identifier "COMMITTED"))"#
  );
}

/// SET TRANSACTION READ ONLY - ISO SQL F111 access mode
#[test]
fn postgres__transactions__set_transaction_read_only__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SET TRANSACTION READ ONLY",
    r#"(SetStatement
  (KeywordSet "SET")
  (Whitespace " ")
  (KeywordTransaction "TRANSACTION")
  (Whitespace " ")
  (Identifier "READ")
  (Whitespace " ")
  (KeywordOnly "ONLY"))"#
  );
}

/// SET TRANSACTION ISOLATION LEVEL REPEATABLE READ - ISO SQL F111
#[test]
fn postgres__transactions__set_transaction_repeatable_read__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SET TRANSACTION ISOLATION LEVEL REPEATABLE READ",
    r#"(SetStatement
  (KeywordSet "SET")
  (Whitespace " ")
  (KeywordTransaction "TRANSACTION")
  (Whitespace " ")
  (Identifier "ISOLATION")
  (Whitespace " ")
  (KeywordLevel "LEVEL")
  (Whitespace " ")
  (KeywordRepeatable "REPEATABLE")
  (Whitespace " ")
  (Identifier "READ"))"#
  );
}
