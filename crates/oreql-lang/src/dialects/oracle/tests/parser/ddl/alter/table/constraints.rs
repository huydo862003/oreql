use super::*;

/// Oracle ALTER TABLE ... MODIFY CONSTRAINT name ENABLE
#[test]
fn oracle__alter_table__modify_constraint__should_parse() {
  assert_tree!(
    OracleDialect,
    "ALTER TABLE t MODIFY CONSTRAINT pk_t ENABLE",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (OracleModifyConstraintClause
    (Whitespace " ")
    (KeywordModify "MODIFY")
    (Whitespace " ")
    (KeywordConstraint "CONSTRAINT")
    (ConstraintName
      (Whitespace " ")
      (Identifier "pk_t"))
    (Whitespace " ")
    (KeywordEnable "ENABLE")))"#
  );
}

/// Oracle ALTER TABLE ... DROP CONSTRAINT
#[test]
fn oracle__alter_table__drop_constraint__should_parse() {
  assert_tree!(
    OracleDialect,
    "ALTER TABLE t DROP CONSTRAINT fk_ref CASCADE",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableDropConstraintClause
    (Whitespace " ")
    (KeywordDrop "DROP")
    (Whitespace " ")
    (KeywordConstraint "CONSTRAINT")
    (Whitespace " ")
    (Identifier "fk_ref")
    (DropBehaviorClause
      (Whitespace " ")
      (KeywordCascade "CASCADE"))))"#
  );
}

/// Oracle ALTER TABLE ... ENABLE CONSTRAINT enforces a named constraint
#[test]
fn oracle__alter_table__enable_constraint__should_parse() {
  assert_tree!(
    OracleDialect,
    "ALTER TABLE t ENABLE CONSTRAINT pk_t",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterEnableConstraintClause
    (Whitespace " ")
    (KeywordEnable "ENABLE")
    (Whitespace " ")
    (KeywordConstraint "CONSTRAINT")
    (ConstraintName
      (Whitespace " ")
      (Identifier "pk_t"))))"#
  );
}

/// Oracle ALTER TABLE ... DISABLE CONSTRAINT suspends enforcement of a constraint
#[test]
fn oracle__alter_table__disable_constraint__should_parse() {
  assert_tree!(
    OracleDialect,
    "ALTER TABLE t DISABLE CONSTRAINT pk_t",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterDisableConstraintClause
    (Whitespace " ")
    (KeywordDisable "DISABLE")
    (Whitespace " ")
    (KeywordConstraint "CONSTRAINT")
    (ConstraintName
      (Whitespace " ")
      (Identifier "pk_t"))))"#
  );
}
