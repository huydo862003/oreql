use super::*;

/// DROP TRIGGER removes a trigger
#[test]
fn drop_trigger() {
  assert_tree!(
    SqliteDialect,
    "DROP TRIGGER tr",
    r#"(DropTriggerStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordTrigger "TRIGGER")
  (TableReference
    (Whitespace " ")
    (Identifier "tr")))"#
  );
}

/* if exists */

/// DROP TRIGGER with IF EXISTS
#[test]
fn if_exists() {
  assert_tree!(
    SqliteDialect,
    "DROP TRIGGER IF EXISTS tr",
    r#"(DropTriggerStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordTrigger "TRIGGER")
  (Whitespace " ")
  (KeywordIf "IF")
  (Whitespace " ")
  (KeywordExists "EXISTS")
  (TableReference
    (Whitespace " ")
    (Identifier "tr")))"#
  );
}
