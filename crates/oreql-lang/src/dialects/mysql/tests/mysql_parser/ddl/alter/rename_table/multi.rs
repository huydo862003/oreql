use super::*;

#[test]
fn mysql__rename_table__multi__should_parse() {
  assert_tree!(
    MysqlDialect,
    "RENAME TABLE t1 TO t1_old, t2 TO t2_new",
    r#"(RenameTableStatement
  (KeywordRename "RENAME")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t1"))
  (Whitespace " ")
  (KeywordTo "TO")
  (TableReference
    (Whitespace " ")
    (Identifier "t1_old"))
  (Comma ",")
  (TableReference
    (Whitespace " ")
    (Identifier "t2"))
  (Whitespace " ")
  (KeywordTo "TO")
  (TableReference
    (Whitespace " ")
    (Identifier "t2_new")))"#
  );
}
