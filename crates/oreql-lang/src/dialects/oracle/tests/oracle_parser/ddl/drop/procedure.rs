use super::*;

#[test]
fn oracle__drop_procedure__should_parse() {
  assert_tree!(
    OracleDialect,
    "DROP PROCEDURE p1",
    r#"(DropProcedureStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordProcedure "PROCEDURE")
  (FunctionReference
    (Whitespace " ")
    (Identifier "p1")))"#
  );
}
