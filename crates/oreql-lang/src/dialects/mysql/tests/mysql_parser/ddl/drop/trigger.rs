use super::*;

/// DROP TRIGGER removes a trigger
#[test]
fn mysql__drop_trigger() {
  assert_tree!(
    MysqlDialect,
    "DROP TRIGGER trg",
    r#"(DropTriggerStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordTrigger "TRIGGER")
  (TableReference
    (Whitespace " ")
    (Identifier "trg")))"#
  );
}

/// DROP TRIGGER IF EXISTS with existence guard
#[test]
fn mysql__drop_trigger__if_exists() {
  assert_tree!(
    MysqlDialect,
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
  (TableReference
    (Whitespace " ")
    (Identifier "trg")))"#
  );
}
