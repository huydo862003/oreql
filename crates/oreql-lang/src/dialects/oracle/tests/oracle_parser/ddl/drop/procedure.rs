use super::*;

#[test]
fn oracle__drop_procedure__basic__should_parse() {
  assert_tree!(
    OracleDialect,
    "DROP PROCEDURE p1",
    r#"(DropProcedureStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordProcedure "PROCEDURE")
  (Whitespace " ")
  (Identifier "p1"))"#
  );
}
