use super::*;

#[test]
fn redshift__alter_procedure__owner_to__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ALTER PROCEDURE my_proc(INTEGER) OWNER TO alice",
    r#"(AlterProcedureStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordProcedure "PROCEDURE")
  (Whitespace " ")
  (Identifier "my_proc")
  (LParen "(")
  (KeywordInteger "INTEGER")
  (RParen ")")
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
fn redshift__alter_procedure__set_schema__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ALTER PROCEDURE my_proc(INTEGER) SET SCHEMA myschema",
    r#"(AlterProcedureStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordProcedure "PROCEDURE")
  (Whitespace " ")
  (Identifier "my_proc")
  (LParen "(")
  (KeywordInteger "INTEGER")
  (RParen ")")
  (AlterSetSchemaClause
    (Whitespace " ")
    (KeywordSet "SET")
    (Whitespace " ")
    (KeywordSchema "SCHEMA")
    (Whitespace " ")
    (Identifier "myschema")))"#
  );
}

#[test]
fn redshift__alter_procedure__rename__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ALTER PROCEDURE myproc RENAME TO newproc",
    r#"(AlterProcedureStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordProcedure "PROCEDURE")
  (Whitespace " ")
  (Identifier "myproc")
  (AlterTableRenameClause
    (Whitespace " ")
    (KeywordRename "RENAME")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (Identifier "newproc")))"#
  );
}
