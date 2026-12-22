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

#[test]
fn base__alter_file_format__rename_other__should_parse() {
  assert_tree!(
    "ALTER FILE FORMAT csv_fmt RENAME TO csv_format",
    r#"(AlterFileFormatStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordFile "FILE")
  (Whitespace " ")
  (KeywordFormat "FORMAT")
  (Whitespace " ")
  (Identifier "csv_fmt")
  (AlterTableRenameClause
    (Whitespace " ")
    (KeywordRename "RENAME")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (Identifier "csv_format")))"#
  );
}

#[test]
fn base__alter_file_format__rename_schema_qualified__should_parse() {
  assert_tree!(
    "ALTER FILE FORMAT myschema.json_fmt RENAME TO myschema.json_format",
    r#"(AlterFileFormatStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordFile "FILE")
  (Whitespace " ")
  (KeywordFormat "FORMAT")
  (DotExpression
    (Whitespace " ")
    (Identifier "myschema")
    (Dot ".")
    (Identifier "json_fmt"))
  (AlterTableRenameClause
    (Whitespace " ")
    (KeywordRename "RENAME")
    (Whitespace " ")
    (KeywordTo "TO")
    (DotExpression
      (Whitespace " ")
      (Identifier "myschema")
      (Dot ".")
      (Identifier "json_format"))))"#
  );
}
