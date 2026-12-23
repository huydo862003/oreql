use super::*;

#[test]
fn oracle__alter_procedure__compile__should_parse() {
  assert_tree!(
    OracleDialect,
    "ALTER PROCEDURE my_proc COMPILE",
    r#"(AlterProcedureStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordProcedure "PROCEDURE")
  (Whitespace " ")
  (Identifier "my_proc")
  (AlterCompileClause
    (Whitespace " ")
    (KeywordCompile "COMPILE")))"#
  );
}

#[test]
fn oracle__alter_procedure__rename__should_parse() {
  assert_tree!(
    OracleDialect,
    "ALTER PROCEDURE my_proc RENAME TO new_proc",
    r#"(AlterProcedureStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordProcedure "PROCEDURE")
  (Whitespace " ")
  (Identifier "my_proc")
  (AlterTableRenameClause
    (Whitespace " ")
    (KeywordRename "RENAME")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (Identifier "new_proc")))"#
  );
}
