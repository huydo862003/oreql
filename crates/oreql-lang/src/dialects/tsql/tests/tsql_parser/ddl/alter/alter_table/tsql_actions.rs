use super::*;

#[test]
fn tsql__alter_table__nocheck_constraint__should_parse() {
  assert_tree!(
    TsqlDialect,
    "ALTER TABLE dbo.t NOCHECK CONSTRAINT fk_t_user",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (DotExpression
    (Whitespace " ")
    (Identifier "dbo")
    (Dot ".")
    (Identifier "t"))
  (TsqlAlterNocheckConstraintClause
    (Whitespace " ")
    (KeywordNocheck "NOCHECK")
    (Whitespace " ")
    (KeywordConstraint "CONSTRAINT")
    (Whitespace " ")
    (Identifier "fk_t_user")))"#
  );
}

#[test]
fn tsql__alter_table__with_check_check_constraint__should_parse() {
  assert_tree!(
    TsqlDialect,
    "ALTER TABLE dbo.t WITH CHECK CHECK CONSTRAINT fk_t_user",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (DotExpression
    (Whitespace " ")
    (Identifier "dbo")
    (Dot ".")
    (Identifier "t"))
  (TsqlAlterWithCheckClause
    (Whitespace " ")
    (KeywordWith "WITH")
    (Whitespace " ")
    (KeywordCheck "CHECK")
    (Whitespace " ")
    (KeywordCheck "CHECK")
    (Whitespace " ")
    (KeywordConstraint "CONSTRAINT")
    (Whitespace " ")
    (Identifier "fk_t_user")))"#
  );
}

#[test]
fn tsql__alter_table__switch_partition__should_parse() {
  assert_tree!(
    TsqlDialect,
    "ALTER TABLE dbo.t SWITCH PARTITION 1 TO dbo.t_archive PARTITION 1",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (DotExpression
    (Whitespace " ")
    (Identifier "dbo")
    (Dot ".")
    (Identifier "t"))
  (TsqlAlterSwitchPartitionClause
    (Whitespace " ")
    (KeywordSwitch "SWITCH")
    (Whitespace " ")
    (KeywordPartition "PARTITION")
    (NumberLiteral
      (Whitespace " ")
      (Number "1"))
    (Whitespace " ")
    (KeywordTo "TO")
    (DotExpression
      (Whitespace " ")
      (Identifier "dbo")
      (Dot ".")
      (Identifier "t_archive"))
    (Whitespace " ")
    (KeywordPartition "PARTITION")
    (NumberLiteral
      (Whitespace " ")
      (Number "1"))))"#
  );
}

#[test]
fn tsql__alter_table__set_system_versioning__should_parse() {
  assert_tree!(
    TsqlDialect,
    "ALTER TABLE dbo.t SET (SYSTEM_VERSIONING = ON (HISTORY_TABLE = dbo.t_history))",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (DotExpression
    (Whitespace " ")
    (Identifier "dbo")
    (Dot ".")
    (Identifier "t"))
  (Whitespace " ")
  (KeywordSet "SET")
  (Whitespace " ")
  (LParen "(")
  (Identifier "SYSTEM_VERSIONING")
  (Whitespace " ")
  (Eq "=")
  (CallExpression
    (Whitespace " ")
    (KeywordOn "ON")
    (Whitespace " ")
    (LParen "(")
    (BinaryExpression
      (Identifier "HISTORY_TABLE")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (DotExpression
        (Whitespace " ")
        (Identifier "dbo")
        (Dot ".")
        (Identifier "t_history")))
    (RParen ")"))
  (RParen ")"))"#
  );
}
