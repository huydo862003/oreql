use super::*;

#[test]
fn oracle__create_table__tablespace__should_parse() {
  assert_tree!(
    OracleDialect,
    "CREATE TABLE emp (id NUMBER) TABLESPACE users",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "emp"))
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordDecimal "NUMBER")))
  (RParen ")")
  (TablespaceProperty
    (Whitespace " ")
    (KeywordTablespace "TABLESPACE")
    (Whitespace " ")
    (Identifier "users")))"#
  );
}

#[test]
fn oracle__create_table__global_temporary_on_commit_preserve__should_parse() {
  assert_tree!(
    OracleDialect,
    "CREATE GLOBAL TEMPORARY TABLE temp_emp (id NUMBER) ON COMMIT PRESERVE ROWS",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordGlobal "GLOBAL")
  (Whitespace " ")
  (KeywordTemporary "TEMPORARY")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "temp_emp"))
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordDecimal "NUMBER")))
  (RParen ")")
  (OnCommitProperty
    (Whitespace " ")
    (KeywordOn "ON")
    (Whitespace " ")
    (KeywordCommit "COMMIT")
    (Whitespace " ")
    (KeywordPreserve "PRESERVE")
    (Whitespace " ")
    (KeywordRows "ROWS")))"#
  );
}
