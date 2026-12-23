use super::*;

#[test]
fn oracle__alter_function__compile__should_parse() {
  assert_tree!(
    OracleDialect,
    "ALTER FUNCTION my_func COMPILE",
    r#"(AlterFunctionStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordFunction "FUNCTION")
  (Whitespace " ")
  (Identifier "my_func")
  (AlterCompileClause
    (Whitespace " ")
    (KeywordCompile "COMPILE")))"#
  );
}

#[test]
fn oracle__alter_function__rename__should_parse() {
  assert_tree!(
    OracleDialect,
    "ALTER FUNCTION my_func RENAME TO new_func",
    r#"(AlterFunctionStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordFunction "FUNCTION")
  (Whitespace " ")
  (Identifier "my_func")
  (AlterTableRenameClause
    (Whitespace " ")
    (KeywordRename "RENAME")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (Identifier "new_func")))"#
  );
}
