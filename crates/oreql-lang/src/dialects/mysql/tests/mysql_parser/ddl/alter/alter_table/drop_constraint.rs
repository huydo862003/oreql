use super::*;

/// ALTER TABLE DROP CONSTRAINT
#[test]
fn mysql__alter_table__drop_constraint() {
  assert_tree!(
    MysqlDialect,
    "ALTER TABLE t DROP CONSTRAINT pk",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordConstraint "CONSTRAINT")
  (Whitespace " ")
  (Identifier "pk"))"#
  );
}

/// ALTER TABLE DROP INDEX (MySQL-specific)
#[test]
fn mysql__alter_table__drop_index() {
  assert_tree!(
    MysqlDialect,
    "ALTER TABLE t DROP INDEX idx",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (Identifier "idx"))"#
  );
}
