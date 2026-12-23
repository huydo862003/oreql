use super::*;

#[test]
fn oracle__alter_table__enable_disable_constraint__should_parse() {
  assert_tree!(
    OracleDialect,
    "ALTER TABLE t ENABLE CONSTRAINT ck_a",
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
      (Identifier "ck_a"))))"#
  );
  assert_tree!(
    OracleDialect,
    "ALTER TABLE t DISABLE CONSTRAINT ck_a",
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
      (Identifier "ck_a"))))"#
  );
}
