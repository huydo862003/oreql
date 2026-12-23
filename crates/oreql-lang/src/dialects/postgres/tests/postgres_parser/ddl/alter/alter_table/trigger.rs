use super::*;

#[test]
fn postgres__alter_table__enable_trigger__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ALTER TABLE t ENABLE TRIGGER my_trig",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterEnableTriggerClause
    (Whitespace " ")
    (KeywordEnable "ENABLE")
    (Whitespace " ")
    (KeywordTrigger "TRIGGER")
    (Whitespace " ")
    (Identifier "my_trig")))"#
  );
}

#[test]
fn postgres__alter_table__disable_trigger_all__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ALTER TABLE t DISABLE TRIGGER ALL",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterDisableTriggerClause
    (Whitespace " ")
    (KeywordDisable "DISABLE")
    (Whitespace " ")
    (KeywordTrigger "TRIGGER")
    (Whitespace " ")
    (KeywordAll "ALL")))"#
  );
}
