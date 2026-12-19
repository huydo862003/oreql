use super::*;

#[test]
fn tsql__drop_procedure__if_exists__should_parse() {
  assert_tree!(
    TsqlDialect,
    "DROP PROCEDURE IF EXISTS dbo.usp_test",
    r#"(DropProcedureStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordProcedure "PROCEDURE")
  (IfExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (FunctionReference
    (Whitespace " ")
    (Identifier "dbo")
    (Dot ".")
    (Identifier "usp_test")))"#
  );
}
