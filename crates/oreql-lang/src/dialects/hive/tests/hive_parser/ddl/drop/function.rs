use super::*;

#[test]
fn hive__drop_function__temporary__should_parse() {
  assert_tree!(
    HiveDialect,
    "DROP TEMPORARY FUNCTION myudf",
    r#"(DropFunctionStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordTemporary "TEMPORARY")
  (Whitespace " ")
  (KeywordFunction "FUNCTION")
  (Whitespace " ")
  (Identifier "myudf"))"#
  );
}

#[test]
fn hive__drop_function__basic__should_parse() {
  assert_tree!(
    HiveDialect,
    "DROP FUNCTION myudf",
    r#"(DropFunctionStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordFunction "FUNCTION")
  (Whitespace " ")
  (Identifier "myudf"))"#
  );
}

#[test]
fn hive__drop_function__if_exists__should_parse() {
  assert_tree!(
    HiveDialect,
    "DROP FUNCTION IF EXISTS myudf",
    r#"(DropFunctionStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordFunction "FUNCTION")
  (IfExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (Whitespace " ")
  (Identifier "myudf"))"#
  );
}
