use super::*;

/// Hive DROP TEMPORARY FUNCTION removes a registered UDF
#[test]
fn hive__drop_function__temporary__should_parse() {
  assert_tree!(
    HiveDialect,
    "DROP TEMPORARY FUNCTION myFunc",
    r#"(DropFunctionStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordTemporary "TEMPORARY")
  (Whitespace " ")
  (KeywordFunction "FUNCTION")
  (Whitespace " ")
  (Identifier "myFunc"))"#
  );
}
