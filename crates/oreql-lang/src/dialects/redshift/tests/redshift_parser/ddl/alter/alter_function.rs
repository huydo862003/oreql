use super::*;

#[test]
fn redshift__alter_function__owner_to__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ALTER FUNCTION f(INTEGER) OWNER TO alice",
    r#"(AlterFunctionStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordFunction "FUNCTION")
  (Whitespace " ")
  (Identifier "f")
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
fn redshift__alter_function__set_schema__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ALTER FUNCTION f(INTEGER) SET SCHEMA myschema",
    r#"(AlterFunctionStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordFunction "FUNCTION")
  (Whitespace " ")
  (Identifier "f")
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
fn redshift__alter_function__rename__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ALTER FUNCTION myfunc(INT) RENAME TO newfunc",
    r#"(AlterFunctionStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordFunction "FUNCTION")
  (Whitespace " ")
  (Identifier "myfunc")
  (LParen "(")
  (KeywordInt "INT")
  (RParen ")")
  (AlterTableRenameClause
    (Whitespace " ")
    (KeywordRename "RENAME")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (Identifier "newfunc")))"#
  );
}
