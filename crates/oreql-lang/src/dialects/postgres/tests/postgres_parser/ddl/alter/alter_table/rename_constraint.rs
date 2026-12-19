use super::*;

#[test]
fn postgres__alter_table__rename_constraint__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ALTER TABLE t RENAME CONSTRAINT old_c TO new_c",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (RenameConstraintClause
    (Whitespace " ")
    (KeywordRename "RENAME")
    (Whitespace " ")
    (KeywordConstraint "CONSTRAINT")
    (Whitespace " ")
    (Identifier "old_c")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (Identifier "new_c")))"#
  );
}
