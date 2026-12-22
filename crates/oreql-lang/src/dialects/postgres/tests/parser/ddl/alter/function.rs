use super::*;

#[test]
fn postgres__alter_function__rename__should_parse() {
  assert_tree!(
    PostgresDialect,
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
fn postgres__alter_function__set_schema__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ALTER FUNCTION my_func SET SCHEMA myschema",
    r#"(AlterFunctionStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordFunction "FUNCTION")
  (Whitespace " ")
  (Identifier "my_func")
  (AlterSetSchemaClause
    (Whitespace " ")
    (KeywordSet "SET")
    (Whitespace " ")
    (KeywordSchema "SCHEMA")
    (Whitespace " ")
    (Identifier "myschema")))"#
  );
}

#[test]
fn postgres__alter_function__owner_to__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ALTER FUNCTION my_func OWNER TO alice",
    r#"(AlterFunctionStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordFunction "FUNCTION")
  (Whitespace " ")
  (Identifier "my_func")
  (AlterOwnerToClause
    (Whitespace " ")
    (KeywordOwner "OWNER")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (Identifier "alice")))"#
  );
}
