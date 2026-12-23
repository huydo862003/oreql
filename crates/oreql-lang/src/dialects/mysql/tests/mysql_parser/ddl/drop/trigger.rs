use super::*;

/// DROP TRIGGER removes a trigger
#[test]
fn mysql__drop_trigger__basic__should_parse() {
  assert_tree!(
    MysqlDialect,
    "DROP TRIGGER trg",
    r#"(DropTriggerStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordTrigger "TRIGGER")
  (Whitespace " ")
  (Identifier "trg"))"#
  );
}

/// DROP TRIGGER IF EXISTS with existence guard
#[test]
fn mysql__drop_trigger__if_exists__should_parse() {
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
  (Whitespace " ")
  (Identifier "trg"))"#
  );
}
