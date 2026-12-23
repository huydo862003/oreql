use super::*;

#[test]
fn oracle__alter_type__rename__should_parse() {
  assert_tree!(
    OracleDialect,
    "ALTER TYPE my_type RENAME TO new_type",
    r#"(AlterTypeStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordType "TYPE")
  (Whitespace " ")
  (Identifier "my_type")
  (AlterTableRenameClause
    (Whitespace " ")
    (KeywordRename "RENAME")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (Identifier "new_type")))"#
  );
}

#[test]
fn oracle__alter_type__compile__should_parse() {
  assert_tree!(
    OracleDialect,
    "ALTER TYPE my_type COMPILE",
    r#"(AlterTypeStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordType "TYPE")
  (Whitespace " ")
  (Identifier "my_type")
  (AlterCompileClause
    (Whitespace " ")
    (KeywordCompile "COMPILE")))"#
  );
}
