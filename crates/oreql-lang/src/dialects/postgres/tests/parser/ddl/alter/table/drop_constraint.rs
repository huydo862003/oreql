use super::*;

/// ALTER TABLE DROP CONSTRAINT (expected to fail until implemented)
#[test]
fn postgres__alter_table__drop_constraint__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ALTER TABLE t DROP CONSTRAINT pk",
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
    (Identifier "pk")))"#
  );
}

#[test]
fn postgres__alter_table__drop_constraint__cascade__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ALTER TABLE t DROP CONSTRAINT chk_a CASCADE",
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
    (Identifier "chk_a")
    (DropBehaviorClause
      (Whitespace " ")
      (KeywordCascade "CASCADE"))))"#
  );
}

#[test]
fn postgres__alter_table__drop_constraint__if_exists__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ALTER TABLE t DROP CONSTRAINT IF EXISTS chk_a",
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
    (IfExistsClause
      (Whitespace " ")
      (KeywordIf "IF")
      (Whitespace " ")
      (KeywordExists "EXISTS"))
    (Whitespace " ")
    (Identifier "chk_a")))"#
  );
}
