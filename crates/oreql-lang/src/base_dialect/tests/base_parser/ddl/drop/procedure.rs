use super::*;

#[test]
fn base__drop_procedure__basic__should_parse() {
  assert_tree!(
    "DROP PROCEDURE my_proc",
    r#"(DropProcedureStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordProcedure "PROCEDURE")
  (Whitespace " ")
  (Identifier "my_proc"))"#
  );
}
