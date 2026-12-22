use super::*;

#[test]
fn base__alter_function__rename__should_parse() {
  assert_tree!(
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

#[test]
fn base__alter_function__rename_schema_qualified__should_parse() {
  assert_tree!(
    "ALTER FUNCTION sales.get_price RENAME TO sales.fetch_price",
    r#"(AlterFunctionStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordFunction "FUNCTION")
  (DotExpression
    (Whitespace " ")
    (Identifier "sales")
    (Dot ".")
    (Identifier "get_price"))
  (AlterTableRenameClause
    (Whitespace " ")
    (KeywordRename "RENAME")
    (Whitespace " ")
    (KeywordTo "TO")
    (DotExpression
      (Whitespace " ")
      (Identifier "sales")
      (Dot ".")
      (Identifier "fetch_price"))))"#
  );
}
