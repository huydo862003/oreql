use super::*;

#[test]
fn postgres__alter_index__rename__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ALTER INDEX myidx RENAME TO newidx",
    r#"(AlterIndexStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (Identifier "myidx")
  (AlterTableRenameClause
    (Whitespace " ")
    (KeywordRename "RENAME")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (Identifier "newidx")))"#
  );
}
