use super::*;

/// DROP FUNCTION removes a function
#[test]
fn mysql__drop_function__basic() {
  assert_tree!(
    MysqlDialect,
    "DROP FUNCTION myfunc",
    r#"(DropFunctionStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordFunction "FUNCTION")
  (FunctionReference
    (Whitespace " ")
    (Identifier "myfunc")))"#
  );
}
