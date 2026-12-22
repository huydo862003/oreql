use super::*;

#[test]
fn base__alter_procedure__rename__should_parse() {
  assert_tree!(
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

#[test]
fn base__alter_procedure__rename_schema_qualified__should_parse() {
  assert_tree!(
    "ALTER PROCEDURE sales.sp_old RENAME TO sales.sp_new",
    r#"(AlterProcedureStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordProcedure "PROCEDURE")
  (DotExpression
    (Whitespace " ")
    (Identifier "sales")
    (Dot ".")
    (Identifier "sp_old"))
  (AlterTableRenameClause
    (Whitespace " ")
    (KeywordRename "RENAME")
    (Whitespace " ")
    (KeywordTo "TO")
    (DotExpression
      (Whitespace " ")
      (Identifier "sales")
      (Dot ".")
      (Identifier "sp_new"))))"#
  );
}
