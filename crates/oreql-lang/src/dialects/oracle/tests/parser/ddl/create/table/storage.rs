use super::*;

/// Oracle CREATE TABLE TABLESPACE - assign table to a specific tablespace
#[test]
fn oracle__create_table__tablespace__should_parse() {
  assert_tree!(
    OracleDialect,
    "CREATE TABLE t (id INT) TABLESPACE users",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (RParen ")")
  (TablespaceProperty
    (Whitespace " ")
    (KeywordTablespace "TABLESPACE")
    (Whitespace " ")
    (Identifier "users")))"#
  );
}

/// Oracle CREATE TABLE COMPRESS - enable block-level compression for storage savings
#[test]
fn oracle__create_table__compress__should_parse() {
  assert_tree!(
    OracleDialect,
    "CREATE TABLE t (id INT) COMPRESS",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (RParen ")")
  (CompressProperty
    (Whitespace " ")
    (KeywordCompress "COMPRESS")))"#
  );
}

/// Oracle CREATE TABLE NOCOMPRESS - disable compression (explicit override of default)
#[test]
fn oracle__create_table__nocompress__should_parse() {
  assert_tree!(
    OracleDialect,
    "CREATE TABLE t (id INT) NOCOMPRESS",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (RParen ")")
  (NocompressProperty
    (Whitespace " ")
    (KeywordNocompress "NOCOMPRESS")))"#
  );
}
