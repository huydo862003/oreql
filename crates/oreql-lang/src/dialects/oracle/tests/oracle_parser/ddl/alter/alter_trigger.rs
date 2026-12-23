use super::*;

#[test]
fn oracle__alter_trigger__compile__should_parse() {
  assert_tree!(
    OracleDialect,
    "ALTER TRIGGER my_trigger COMPILE",
    r#"(AlterTriggerStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTrigger "TRIGGER")
  (Whitespace " ")
  (Identifier "my_trigger")
  (AlterCompileClause
    (Whitespace " ")
    (KeywordCompile "COMPILE")))"#
  );
}

#[test]
fn oracle__alter_trigger__enable__should_parse() {
  assert_tree!(
    OracleDialect,
    "ALTER TRIGGER my_trigger ENABLE",
    r#"(AlterTriggerStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTrigger "TRIGGER")
  (Whitespace " ")
  (Identifier "my_trigger")
  (AlterEnableClause
    (Whitespace " ")
    (KeywordEnable "ENABLE")))"#
  );
}

#[test]
fn oracle__alter_trigger__disable__should_parse() {
  assert_tree!(
    OracleDialect,
    "ALTER TRIGGER my_trigger DISABLE",
    r#"(AlterTriggerStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTrigger "TRIGGER")
  (Whitespace " ")
  (Identifier "my_trigger")
  (AlterDisableClause
    (Whitespace " ")
    (KeywordDisable "DISABLE")))"#
  );
}

#[test]
fn oracle__alter_trigger__rename__should_parse() {
  assert_tree!(
    OracleDialect,
    "ALTER TRIGGER my_trigger RENAME TO new_trigger",
    r#"(AlterTriggerStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTrigger "TRIGGER")
  (Whitespace " ")
  (Identifier "my_trigger")
  (AlterTableRenameClause
    (Whitespace " ")
    (KeywordRename "RENAME")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (Identifier "new_trigger")))"#
  );
}
