use super::*;

#[test]
fn oracle__create_table__basic__should_parse() {
  assert_tree!(
    OracleDialect,
    "CREATE TABLE t (col INTEGER)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "col")
    (DataType
      (Whitespace " ")
      (KeywordInteger "INTEGER")))
  (RParen ")"))"#
  );
}

/// Oracle CREATE GLOBAL TEMPORARY TABLE - session/transaction temp table
#[test]
fn oracle__create_table__global_temporary__should_parse() {
  assert_tree!(
    OracleDialect,
    "CREATE GLOBAL TEMPORARY TABLE tmp (id INT) ON COMMIT DELETE ROWS",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordGlobal "GLOBAL")
  (Whitespace " ")
  (KeywordTemporary "TEMPORARY")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "tmp")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (RParen ")")
  (OnCommitProperty
    (Whitespace " ")
    (KeywordOn "ON")
    (Whitespace " ")
    (KeywordCommit "COMMIT")
    (Whitespace " ")
    (KeywordDelete "DELETE")
    (Whitespace " ")
    (KeywordRows "ROWS")))"#
  );
}

/// Oracle CREATE PRIVATE TEMPORARY TABLE (KeywordPrivate + KeywordTemporary)
#[test]
fn oracle__create_table__private_temporary__should_parse() {
  assert_tree!(
    OracleDialect,
    "CREATE PRIVATE TEMPORARY TABLE ora_ptt_t (id NUMBER)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordPrivate "PRIVATE")
  (Whitespace " ")
  (KeywordTemporary "TEMPORARY")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "ora_ptt_t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordNumber "NUMBER")))
  (RParen ")"))"#
  );
}

/// Oracle `CREATE DUPLICATED TABLE t (...)` sharding duplicated table
///
/// Oracle `CREATE DUPLICATED TABLE t (...)` sharded table
#[test]
fn oracle__create_duplicated_table() {
  assert_tree!(
    OracleDialect,
    "CREATE DUPLICATED TABLE t (id NUMBER)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordDuplicated "DUPLICATED")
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
      (KeywordNumber "NUMBER")))
  (RParen ")"))"#
  );
}

/// Oracle `CREATE IMMUTABLE TABLE t (...) NO DROP UNTIL n DAYS IDLE NO DELETE UNTIL n DAYS AFTER INSERT`
#[test]
fn oracle__create_immutable_table() {
  assert_tree!(
    OracleDialect,
    "CREATE IMMUTABLE TABLE t (id NUMBER) NO DROP UNTIL 16 DAYS IDLE NO DELETE UNTIL 16 DAYS AFTER INSERT",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordImmutable "IMMUTABLE")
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
      (KeywordNumber "NUMBER")))
  (RParen ")")
  (OracleBlockchainTableModifier
    (Whitespace " ")
    (KeywordNo "NO")
    (Whitespace " ")
    (KeywordDrop "DROP")
    (Whitespace " ")
    (KeywordUntil "UNTIL")
    (Whitespace " ")
    (Number "16")
    (Whitespace " ")
    (Identifier "DAYS")
    (Whitespace " ")
    (Identifier "IDLE")
    (Whitespace " ")
    (KeywordNo "NO")
    (Whitespace " ")
    (KeywordDelete "DELETE")
    (Whitespace " ")
    (KeywordUntil "UNTIL")
    (Whitespace " ")
    (Number "16")
    (Whitespace " ")
    (Identifier "DAYS")
    (Whitespace " ")
    (KeywordAfter "AFTER")
    (Whitespace " ")
    (KeywordInsert "INSERT")))"#
  );
}

/// Oracle `CREATE TABLE t (...) LOGGING` storage logging property
#[test]
fn oracle__create_table__logging() {
  assert_tree!(
    OracleDialect,
    "CREATE TABLE t (id NUMBER) LOGGING",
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
      (KeywordNumber "NUMBER")))
  (RParen ")")
  (OracleLoggingProperty
    (Whitespace " ")
    (KeywordLogging "LOGGING")))"#
  );
}

/// Oracle `CREATE TABLE t (...) NOLOGGING` storage no-logging property
#[test]
fn oracle__create_table__nologging() {
  assert_tree!(
    OracleDialect,
    "CREATE TABLE t (id NUMBER) NOLOGGING",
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
      (KeywordNumber "NUMBER")))
  (RParen ")")
  (OracleNologgingProperty
    (Whitespace " ")
    (KeywordNologging "NOLOGGING")))"#
  );
}

/// Oracle `CREATE TABLE t (...) SHARING = METADATA` application container sharing
#[test]
fn oracle__create_table__sharing_metadata() {
  assert_tree!(
    OracleDialect,
    "CREATE TABLE t (id NUMBER) SHARING = METADATA",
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
      (KeywordNumber "NUMBER")))
  (RParen ")")
  (OracleSharingProperty
    (Whitespace " ")
    (KeywordSharing "SHARING")
    (Whitespace " ")
    (Eq "=")
    (Whitespace " ")
    (Identifier "METADATA")))"#
  );
}
