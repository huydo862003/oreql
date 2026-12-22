use super::*;

/// T-SQL ALTER TABLE ENABLE|DISABLE TRIGGER
#[test]
fn tsql__alter_table__enable_disable_trigger__should_parse() {
  assert_tree!(
    TsqlDialect,
    "ALTER TABLE t ENABLE TRIGGER ALL",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (TsqlAlterEnableDisableClause
    (Whitespace " ")
    (KeywordEnable "ENABLE")
    (Whitespace " ")
    (KeywordTrigger "TRIGGER")
    (Whitespace " ")
    (KeywordAll "ALL")))"#
  );
  assert_tree!(
    TsqlDialect,
    "ALTER TABLE t DISABLE TRIGGER trig_name",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (TsqlAlterEnableDisableClause
    (Whitespace " ")
    (KeywordDisable "DISABLE")
    (Whitespace " ")
    (KeywordTrigger "TRIGGER")
    (Whitespace " ")
    (Identifier "trig_name")))"#
  );
}

/// T-SQL ALTER TABLE ENABLE CHANGE_TRACKING WITH (TRACK_COLUMNS_UPDATED = ON)
#[test]
fn tsql__alter_table__enable_change_tracking__should_parse() {
  assert_tree!(
    TsqlDialect,
    "ALTER TABLE t ENABLE CHANGE_TRACKING WITH (TRACK_COLUMNS_UPDATED = ON)",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (TsqlAlterEnableDisableClause
    (Whitespace " ")
    (KeywordEnable "ENABLE")
    (Whitespace " ")
    (Identifier "CHANGE_TRACKING")
    (Whitespace " ")
    (KeywordWith "WITH")
    (Whitespace " ")
    (LParen "(")
    (BinaryExpression
      (Identifier "TRACK_COLUMNS_UPDATED")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (Whitespace " ")
      (KeywordOn "ON"))
    (RParen ")")))"#
  );
}

/// T-SQL ALTER TABLE SET (LOCK_ESCALATION = TABLE)
#[test]
fn tsql__alter_table__set_lock_escalation__should_parse() {
  assert_tree!(
    TsqlDialect,
    "ALTER TABLE t SET (LOCK_ESCALATION = TABLE)",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordSet "SET")
  (Whitespace " ")
  (LParen "(")
  (Identifier "LOCK_ESCALATION")
  (Whitespace " ")
  (Eq "=")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (RParen ")"))"#
  );
}

/// T-SQL ALTER TABLE REBUILD WITH (DATA_COMPRESSION = PAGE)
#[test]
fn tsql__alter_table__rebuild__should_parse() {
  assert_tree!(
    TsqlDialect,
    "ALTER TABLE t REBUILD WITH (DATA_COMPRESSION = PAGE)",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (TsqlAlterRebuildClause
    (Whitespace " ")
    (KeywordRebuild "REBUILD")
    (Whitespace " ")
    (KeywordWith "WITH")
    (Whitespace " ")
    (LParen "(")
    (BinaryExpression
      (Identifier "DATA_COMPRESSION")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (Whitespace " ")
      (Identifier "PAGE"))
    (RParen ")")))"#
  );
}

/// T-SQL ALTER TABLE SET (SYSTEM_VERSIONING = ON)
#[test]
fn tsql__alter_table__set_system_versioning__should_parse() {
  assert_tree!(
    TsqlDialect,
    "ALTER TABLE t SET (SYSTEM_VERSIONING = ON)",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordSet "SET")
  (Whitespace " ")
  (LParen "(")
  (Identifier "SYSTEM_VERSIONING")
  (Whitespace " ")
  (Eq "=")
  (Whitespace " ")
  (KeywordOn "ON")
  (RParen ")"))"#
  );
}

/// T-SQL ALTER TABLE SWITCH TO t2
#[test]
fn tsql__alter_table__switch__should_parse() {
  assert_tree!(
    TsqlDialect,
    "ALTER TABLE t SWITCH TO t2",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (TsqlAlterSwitchPartitionClause
    (Whitespace " ")
    (KeywordSwitch "SWITCH")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (Identifier "t2")))"#
  );
}
