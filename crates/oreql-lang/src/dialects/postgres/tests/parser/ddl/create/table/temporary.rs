use super::*;

/// CREATE TEMP TABLE for temporary table creation
#[test]
fn postgres__create_table__temporary__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE TEMP TABLE t (a INTEGER)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTemp "TEMP")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "a")
    (DataType
      (Whitespace " ")
      (KeywordInteger "INTEGER")))
  (RParen ")"))"#
  );
}

#[test]
fn postgres__create_table__temporary_if_not_exists__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE TEMPORARY TABLE IF NOT EXISTS t (a INTEGER)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTemporary "TEMPORARY")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (IfNotExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordNot "NOT")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "a")
    (DataType
      (Whitespace " ")
      (KeywordInteger "INTEGER")))
  (RParen ")"))"#
  );
}

#[test]
fn postgres__create_table__temp_on_commit__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE TEMP TABLE t (a INTEGER) ON COMMIT DROP",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTemp "TEMP")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "a")
    (DataType
      (Whitespace " ")
      (KeywordInteger "INTEGER")))
  (RParen ")")
  (OnCommitProperty
    (Whitespace " ")
    (KeywordOn "ON")
    (Whitespace " ")
    (KeywordCommit "COMMIT")
    (Whitespace " ")
    (KeywordDrop "DROP")))"#
  );
}
