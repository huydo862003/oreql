use super::*;

/// ALTER TABLE DROP CONSTRAINT
#[test]
fn mysql__alter_table__drop_constraint__should_parse() {
  assert_tree!(
    MysqlDialect,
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

/// ALTER TABLE DROP INDEX (MySQL-specific)
#[test]
fn mysql__alter_table__drop_index__should_parse() {
  assert_tree!(
    MysqlDialect,
    "ALTER TABLE t DROP INDEX idx",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (MysqlAlterDropIndexClause
    (Whitespace " ")
    (KeywordDrop "DROP")
    (Whitespace " ")
    (KeywordIndex "INDEX")
    (Whitespace " ")
    (Identifier "idx")))"#
  );
}
