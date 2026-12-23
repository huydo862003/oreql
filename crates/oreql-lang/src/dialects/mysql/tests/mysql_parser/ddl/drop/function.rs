use super::*;

/// DROP FUNCTION removes a function
#[test]
fn mysql__drop_function__basic__should_parse() {
  assert_tree!(
    MysqlDialect,
    "DROP FUNCTION myfunc",
    r#"(DropFunctionStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordFunction "FUNCTION")
  (Whitespace " ")
  (Identifier "myfunc"))"#
  );
}
