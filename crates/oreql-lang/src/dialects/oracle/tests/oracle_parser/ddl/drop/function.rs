use super::*;

#[test]
fn oracle__drop_function__basic__should_parse() {
  assert_tree!(
    OracleDialect,
    "DROP FUNCTION fn_calc",
    r#"(DropFunctionStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordFunction "FUNCTION")
  (Whitespace " ")
  (Identifier "fn_calc"))"#
  );
}
