use super::*;

#[test]
fn tsql__drop_function__basic__should_parse() {
  assert_tree!(
    TsqlDialect,
    "DROP FUNCTION myfunc",
    r#"(DropFunctionStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordFunction "FUNCTION")
  (Whitespace " ")
  (Identifier "myfunc"))"#
  );
}
