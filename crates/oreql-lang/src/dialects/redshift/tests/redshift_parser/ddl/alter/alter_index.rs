use super::*;

#[test]
fn redshift__alter_index__rename__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ALTER INDEX my_idx RENAME TO new_idx",
    r#"(AlterIndexStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (Identifier "my_idx")
  (AlterTableRenameClause
    (Whitespace " ")
    (KeywordRename "RENAME")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (Identifier "new_idx")))"#
  );
}
