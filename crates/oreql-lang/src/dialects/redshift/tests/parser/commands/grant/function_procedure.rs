use super::*;

#[test]
fn redshift__grant__execute_on_function__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "GRANT EXECUTE ON FUNCTION myfunc TO user1",
    r#"(GrantStatement
  (KeywordGrant "GRANT")
  (PrivilegeList
    (Privilege
      (Whitespace " ")
      (KeywordExecute "EXECUTE")))
  (GrantTargetClause
    (Whitespace " ")
    (KeywordOn "ON")
    (Whitespace " ")
    (KeywordFunction "FUNCTION")
    (Whitespace " ")
    (Identifier "myfunc"))
  (Whitespace " ")
  (KeywordTo "TO")
  (GranteeList
    (Grantee
      (Whitespace " ")
      (Identifier "user1"))))"#
  );
}

#[test]
fn redshift__grant__execute_on_procedure__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "GRANT EXECUTE ON PROCEDURE myproc() TO user1",
    r#"(GrantStatement
  (KeywordGrant "GRANT")
  (PrivilegeList
    (Privilege
      (Whitespace " ")
      (KeywordExecute "EXECUTE")))
  (GrantTargetClause
    (Whitespace " ")
    (KeywordOn "ON")
    (Whitespace " ")
    (KeywordProcedure "PROCEDURE")
    (Whitespace " ")
    (Identifier "myproc")
    (LParen "(")
    (RParen ")"))
  (Whitespace " ")
  (KeywordTo "TO")
  (GranteeList
    (Grantee
      (Whitespace " ")
      (Identifier "user1"))))"#
  );
}

#[test]
fn redshift__grant__execute_on_all_functions_in_schema__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "GRANT EXECUTE ON ALL FUNCTIONS IN SCHEMA s TO alice",
    r#"(GrantStatement
  (KeywordGrant "GRANT")
  (PrivilegeList
    (Privilege
      (Whitespace " ")
      (KeywordExecute "EXECUTE")))
  (GrantTargetClause
    (Whitespace " ")
    (KeywordOn "ON")
    (Whitespace " ")
    (KeywordAll "ALL")
    (Whitespace " ")
    (KeywordFunctions "FUNCTIONS")
    (Whitespace " ")
    (KeywordIn "IN")
    (Whitespace " ")
    (KeywordSchema "SCHEMA")
    (Whitespace " ")
    (Identifier "s"))
  (Whitespace " ")
  (KeywordTo "TO")
  (GranteeList
    (Grantee
      (Whitespace " ")
      (Identifier "alice"))))"#
  );
}

#[test]
fn redshift__grant__execute_on_external_function__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "GRANT EXECUTE ON EXTERNAL FUNCTION my_func(int) TO user1",
    r#"(GrantStatement
  (KeywordGrant "GRANT")
  (PrivilegeList
    (Privilege
      (Whitespace " ")
      (KeywordExecute "EXECUTE")))
  (GrantTargetClause
    (Whitespace " ")
    (KeywordOn "ON")
    (Whitespace " ")
    (KeywordExternal "EXTERNAL")
    (Whitespace " ")
    (KeywordFunction "FUNCTION")
    (Whitespace " ")
    (Identifier "my_func")
    (LParen "(")
    (KeywordInt "int")
    (RParen ")"))
  (Whitespace " ")
  (KeywordTo "TO")
  (GranteeList
    (Grantee
      (Whitespace " ")
      (Identifier "user1"))))"#
  );
}
