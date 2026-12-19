use super::*;

#[test]
fn base__drop_function__with_if_exists__should_parse() {
  assert_tree!(
    "DROP FUNCTION IF EXISTS f",
    r#"(DropFunctionStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordFunction "FUNCTION")
  (IfExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (FunctionReference
    (Whitespace " ")
    (Identifier "f")))"#
  );
}
