use super::*;

#[test]
fn oracle__alter_index__rename__should_parse() {
  assert_tree!(
    OracleDialect,
    "ALTER INDEX idx RENAME TO idx2",
    r#"(AlterIndexStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (Identifier "idx")
  (AlterTableRenameClause
    (Whitespace " ")
    (KeywordRename "RENAME")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (Identifier "idx2")))"#
  );
}
