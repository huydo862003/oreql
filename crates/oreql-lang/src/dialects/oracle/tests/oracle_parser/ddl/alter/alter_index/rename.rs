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
  (TableReference
    (Whitespace " ")
    (Identifier "idx"))
  (Whitespace " ")
  (KeywordRename "RENAME")
  (Whitespace " ")
  (KeywordTo "TO")
  (TableReference
    (Whitespace " ")
    (Identifier "idx2")))"#
  );
}
