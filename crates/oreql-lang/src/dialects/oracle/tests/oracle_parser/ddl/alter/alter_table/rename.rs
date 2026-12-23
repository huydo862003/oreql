use super::*;

#[test]
fn oracle__alter_table__rename__should_parse() {
  assert_tree!(
    OracleDialect,
    "ALTER TABLE t RENAME TO t2",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableRenameClause
    (Whitespace " ")
    (KeywordRename "RENAME")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (Identifier "t2")))"#
  );
}
