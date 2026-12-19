use super::*;

/// DROP TRIGGER ON table
#[test]
fn postgres__drop_trigger__basic__should_parse() {
  assert_tree!(
    PostgresDialect,
    "DROP TRIGGER tr ON t",
    r#"(DropTriggerStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordTrigger "TRIGGER")
  (TableReference
    (Whitespace " ")
    (Identifier "tr"))
  (Whitespace " ")
  (KeywordOn "ON")
  (TableReference
    (Whitespace " ")
    (Identifier "t")))"#
  );
}

/// DROP TRIGGER IF EXISTS ON table
#[test]
fn postgres__drop_trigger__if_exists__should_parse() {
  assert_tree!(
    PostgresDialect,
    "DROP TRIGGER IF EXISTS tr ON t",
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
    (Identifier "tr"))
  (Whitespace " ")
  (KeywordOn "ON")
  (TableReference
    (Whitespace " ")
    (Identifier "t")))"#
  );
}
