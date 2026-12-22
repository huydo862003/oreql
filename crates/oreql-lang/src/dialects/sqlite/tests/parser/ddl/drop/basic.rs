use super::*;

/// SQLite DROP VIEW
#[test]
fn sqlite__drop_view__should_parse() {
  assert_tree!(
    SqliteDialect,
    "DROP VIEW IF EXISTS v",
    r#"(DropViewStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordView "VIEW")
  (IfExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (Whitespace " ")
  (Identifier "v"))"#
  );
}

/// SQLite DROP TRIGGER
#[test]
fn sqlite__drop_trigger__should_parse() {
  assert_tree!(
    SqliteDialect,
    "DROP TRIGGER trg",
    r#"(DropTriggerStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordTrigger "TRIGGER")
  (Whitespace " ")
  (Identifier "trg"))"#
  );
}

/// SQLite DROP TRIGGER IF EXISTS
#[test]
fn sqlite__drop_trigger__if_exists__should_parse() {
  assert_tree!(
    SqliteDialect,
    "DROP TRIGGER IF EXISTS trg",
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
  (Identifier "trg"))"#
  );
}
