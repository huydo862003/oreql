use super::*;

#[test]
fn postgres__alter_procedure__rename__should_parse() {
  assert_tree!(
    PostgresDialect,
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
fn postgres__alter_procedure__owner_to__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ALTER PROCEDURE my_proc OWNER TO alice",
    r#"(AlterProcedureStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordProcedure "PROCEDURE")
  (Whitespace " ")
  (Identifier "my_proc")
  (AlterOwnerToClause
    (Whitespace " ")
    (KeywordOwner "OWNER")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (Identifier "alice")))"#
  );
}

#[test]
fn postgres__alter_procedure__schema_qualified__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ALTER PROCEDURE myschema.p RENAME TO new_p",
    r#"(AlterProcedureStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordProcedure "PROCEDURE")
  (DotExpression
    (Whitespace " ")
    (Identifier "myschema")
    (Dot ".")
    (Identifier "p"))
  (AlterTableRenameClause
    (Whitespace " ")
    (KeywordRename "RENAME")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (Identifier "new_p")))"#
  );
}
