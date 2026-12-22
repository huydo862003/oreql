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

#[test]
fn base__drop_procedure__if_exists__should_parse() {
  assert_tree!(
    "DROP PROCEDURE IF EXISTS sp_process",
    r#"(DropProcedureStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordProcedure "PROCEDURE")
  (IfExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (Whitespace " ")
  (Identifier "sp_process"))"#
  );
}
