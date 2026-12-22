use super::*;

/// SET CONSTRAINTS ALL DEFERRED - ISO SQL E141
#[test]
fn base__set__constraints_all_deferred__should_parse() {
  assert_tree!(
    "SET CONSTRAINTS ALL DEFERRED",
    r#"(SetStatement
  (KeywordSet "SET")
  (Whitespace " ")
  (KeywordConstraints "CONSTRAINTS")
  (Whitespace " ")
  (KeywordAll "ALL")
  (Whitespace " ")
  (KeywordDeferred "DEFERRED"))"#
  );
}

/// SET CONSTRAINTS ALL IMMEDIATE - ISO SQL E141
#[test]
fn base__set__constraints_all_immediate__should_parse() {
  assert_tree!(
    "SET CONSTRAINTS ALL IMMEDIATE",
    r#"(SetStatement
  (KeywordSet "SET")
  (Whitespace " ")
  (KeywordConstraints "CONSTRAINTS")
  (Whitespace " ")
  (KeywordAll "ALL")
  (Whitespace " ")
  (KeywordImmediate "IMMEDIATE"))"#
  );
}

/// SET CONSTRAINTS name DEFERRED - ISO SQL E141
#[test]
fn base__set__constraints_named_deferred__should_parse() {
  assert_tree!(
    "SET CONSTRAINTS fk_orders DEFERRED",
    r#"(SetStatement
  (KeywordSet "SET")
  (Whitespace " ")
  (KeywordConstraints "CONSTRAINTS")
  (Whitespace " ")
  (Identifier "fk_orders")
  (Whitespace " ")
  (KeywordDeferred "DEFERRED"))"#
  );
}
