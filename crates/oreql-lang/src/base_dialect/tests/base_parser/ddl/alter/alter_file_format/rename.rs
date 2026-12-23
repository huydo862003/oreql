use super::*;

#[test]
fn base__alter_file_format__rename__should_parse() {
  assert_tree!(
    "ALTER FILE FORMAT my_fmt RENAME TO new_fmt",
    r#"(AlterFileFormatStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordFile "FILE")
  (Whitespace " ")
  (KeywordFormat "FORMAT")
  (Whitespace " ")
  (Identifier "my_fmt")
  (AlterTableRenameClause
    (Whitespace " ")
    (KeywordRename "RENAME")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (Identifier "new_fmt")))"#
  );
}
