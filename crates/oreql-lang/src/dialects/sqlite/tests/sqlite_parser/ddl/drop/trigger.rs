use super::*;

/// DROP TRIGGER removes a trigger
#[test]
fn sqlite__drop_trigger__basic__should_parse() {
  assert_tree!(
    SqliteDialect,
    "DROP TRIGGER tr",
    r#"(DropTriggerStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordTrigger "TRIGGER")
  (Whitespace " ")
  (Identifier "tr"))"#
  );
}

/* if exists */

/// DROP TRIGGER with IF EXISTS
#[test]
fn sqlite__drop_trigger__if_exists__should_parse() {
  assert_tree!(
    SqliteDialect,
    "DROP TRIGGER IF EXISTS tr",
    r#"(DropTriggerStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordTrigger "TRIGGER")
  (IfExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (Whitespace " ")
  (Identifier "tr"))"#
  );
}
