use super::*;

/// SET CONSTRAINTS ALL DEFERRED - ISO SQL E141
#[test]
fn postgres__set__constraints_all_deferred__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SET CONSTRAINTS ALL DEFERRED",
    r#"(ErrorNode
  (Whitespace " ")
  (KeywordAll "ALL")
  (Whitespace " ")
  (KeywordDeferred "DEFERRED"))"#
  );
}

/// SET CONSTRAINTS ALL IMMEDIATE - ISO SQL E141
#[test]
fn postgres__set__constraints_all_immediate__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SET CONSTRAINTS ALL IMMEDIATE",
    r#"(ErrorNode
  (Whitespace " ")
  (KeywordAll "ALL")
  (Whitespace " ")
  (KeywordImmediate "IMMEDIATE"))"#
  );
}

/// SET CONSTRAINTS name DEFERRED - ISO SQL E141
#[test]
fn postgres__set__constraints_named_deferred__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SET CONSTRAINTS fk_orders DEFERRED",
    r#"(ErrorNode
  (Whitespace " ")
  (Identifier "fk_orders")
  (Whitespace " ")
  (KeywordDeferred "DEFERRED"))"#
  );
}
