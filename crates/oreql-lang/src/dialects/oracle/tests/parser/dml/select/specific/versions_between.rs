use super::*;

#[test]
fn oracle__select__versions_between_scn__should_parse() {
  assert_tree!(
    OracleDialect,
    "SELECT id, name FROM emp VERSIONS BETWEEN SCN MINVALUE AND MAXVALUE",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "id")
      (Comma ",")
      (Whitespace " ")
      (Identifier "name")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (VersionsBetweenExpression
        (Whitespace " ")
        (Identifier "emp")
        (Whitespace " ")
        (KeywordVersions "VERSIONS")
        (Whitespace " ")
        (KeywordBetween "BETWEEN")
        (Whitespace " ")
        (Identifier "SCN")
        (BinaryExpression
          (Whitespace " ")
          (KeywordMinvalue "MINVALUE")
          (Operator
            (Whitespace " ")
            (KeywordAnd "AND"))
          (Whitespace " ")
          (KeywordMaxvalue "MAXVALUE"))))))"#
  );
}

#[test]
fn oracle__select__versions_between_timestamp__should_parse() {
  assert_tree!(
    OracleDialect,
    "SELECT * FROM t VERSIONS BETWEEN TIMESTAMP '2024-01-01' AND '2024-12-31'",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (StarExpression
        (Whitespace " ")
        (Star "*"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (VersionsBetweenExpression
        (Whitespace " ")
        (Identifier "t")
        (Whitespace " ")
        (KeywordVersions "VERSIONS")
        (Whitespace " ")
        (KeywordBetween "BETWEEN")
        (Whitespace " ")
        (KeywordTimestamp "TIMESTAMP")
        (BinaryExpression
          (StringLiteral
            (Whitespace " ")
            (String "'2024-01-01'"))
          (Operator
            (Whitespace " ")
            (KeywordAnd "AND"))
          (StringLiteral
            (Whitespace " ")
            (String "'2024-12-31'")))))))"#
  );
}

#[test]
fn oracle__select__versions_between_scn_range__should_parse() {
  assert_tree!(
    OracleDialect,
    "SELECT * FROM t VERSIONS BETWEEN SCN 100 AND 200",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (StarExpression
        (Whitespace " ")
        (Star "*"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (VersionsBetweenExpression
        (Whitespace " ")
        (Identifier "t")
        (Whitespace " ")
        (KeywordVersions "VERSIONS")
        (Whitespace " ")
        (KeywordBetween "BETWEEN")
        (Whitespace " ")
        (Identifier "SCN")
        (BinaryExpression
          (NumberLiteral
            (Whitespace " ")
            (Number "100"))
          (Operator
            (Whitespace " ")
            (KeywordAnd "AND"))
          (NumberLiteral
            (Whitespace " ")
            (Number "200")))))))"#
  );
}

/// Oracle `VERSIONS PERIOD FOR p BETWEEN ts1 AND ts2` application-time temporal query
#[test]
fn oracle__select__versions_period_for__should_parse() {
  assert_tree!(
    OracleDialect,
    "SELECT * FROM t VERSIONS PERIOD FOR valid_time BETWEEN ts1 AND ts2",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (StarExpression
        (Whitespace " ")
        (Star "*"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (VersionsBetweenExpression
        (Whitespace " ")
        (Identifier "t")
        (Whitespace " ")
        (KeywordVersions "VERSIONS")
        (Whitespace " ")
        (KeywordPeriod "PERIOD")
        (Whitespace " ")
        (KeywordFor "FOR")
        (Whitespace " ")
        (Identifier "valid_time")
        (Whitespace " ")
        (KeywordBetween "BETWEEN")
        (BinaryExpression
          (Whitespace " ")
          (Identifier "ts1")
          (Operator
            (Whitespace " ")
            (KeywordAnd "AND"))
          (Whitespace " ")
          (Identifier "ts2"))))))"#
  );
}

/// Oracle `AS OF PERIOD FOR p ts` application-time AS OF query
#[test]
fn oracle__select__as_of_period_for__should_parse() {
  assert_tree!(
    OracleDialect,
    "SELECT * FROM t AS OF PERIOD FOR valid_time DATE '2024-01-01'",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (StarExpression
        (Whitespace " ")
        (Star "*"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (VersionsBetweenExpression
        (Whitespace " ")
        (Identifier "t")
        (Whitespace " ")
        (KeywordAs "AS")
        (Whitespace " ")
        (KeywordOf "OF")
        (Whitespace " ")
        (KeywordPeriod "PERIOD")
        (Whitespace " ")
        (KeywordFor "FOR")
        (Whitespace " ")
        (Identifier "valid_time")
        (DateLiteral
          (Whitespace " ")
          (KeywordDate "DATE")
          (StringLiteral
            (Whitespace " ")
            (String "'2024-01-01'")))))))"#
  );
}

/// Oracle `TABLE(collection_expr)` table collection expression in FROM clause
///
/// Parses correctly as a CallExpression with `TABLE` as keyword/function
#[test]
fn oracle__select__table_collection__should_parse() {
  assert_tree!(
    OracleDialect,
    "SELECT * FROM TABLE(get_items())",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (StarExpression
        (Whitespace " ")
        (Star "*"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (CallExpression
        (Whitespace " ")
        (KeywordTable "TABLE")
        (LParen "(")
        (CallExpression
          (Identifier "get_items")
          (LParen "(")
          (RParen ")"))
        (RParen ")")))))"#
  );
}

/// Oracle `CONTAINERS(schema.t)` CDB query: parses as CallExpression
#[test]
fn oracle__select__containers__should_parse() {
  assert_tree!(
    OracleDialect,
    "SELECT * FROM CONTAINERS(cdb.dba_tables)",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (StarExpression
        (Whitespace " ")
        (Star "*"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (CallExpression
        (Whitespace " ")
        (Identifier "CONTAINERS")
        (LParen "(")
        (DotExpression
          (Identifier "cdb")
          (Dot ".")
          (Identifier "dba_tables"))
        (RParen ")")))))"#
  );
}

/// VERSIONS_XID and other Flashback Version Query pseudo-columns
#[test]
fn oracle__select__versions_xid_pseudocols__should_parse() {
  assert_tree!(
    OracleDialect,
    "SELECT VERSIONS_XID, VERSIONS_STARTSCN FROM t VERSIONS BETWEEN SCN 100 AND 200",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "VERSIONS_XID")
      (Comma ",")
      (Whitespace " ")
      (Identifier "VERSIONS_STARTSCN")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (VersionsBetweenExpression
        (Whitespace " ")
        (Identifier "t")
        (Whitespace " ")
        (KeywordVersions "VERSIONS")
        (Whitespace " ")
        (KeywordBetween "BETWEEN")
        (Whitespace " ")
        (Identifier "SCN")
        (BinaryExpression
          (NumberLiteral
            (Whitespace " ")
            (Number "100"))
          (Operator
            (Whitespace " ")
            (KeywordAnd "AND"))
          (NumberLiteral
            (Whitespace " ")
            (Number "200")))))))"#
  );
}

/// Oracle `SHARDS(schema.t)` sharded DB query: parses as CallExpression (like CONTAINERS)
#[test]
fn oracle__select__shards__should_parse() {
  assert_tree!(
    OracleDialect,
    "SELECT * FROM SHARDS(cdb.dba_tables)",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (StarExpression
        (Whitespace " ")
        (Star "*"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (CallExpression
        (Whitespace " ")
        (Identifier "SHARDS")
        (LParen "(")
        (DotExpression
          (Identifier "cdb")
          (Dot ".")
          (Identifier "dba_tables"))
        (RParen ")")))))"#
  );
}

/// Oracle `SELECT * FROM (subquery) WITH READ ONLY` inline view constraint
#[test]
fn oracle__select__inline_view_read_only__should_parse() {
  assert_tree!(
    OracleDialect,
    "SELECT * FROM (SELECT * FROM t) WITH READ ONLY",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (StarExpression
        (Whitespace " ")
        (Star "*"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (SubqueryExpression
        (Whitespace " ")
        (LParen "(")
        (SelectStatement
          (SelectClause
            (KeywordSelect "SELECT")
            (SelectExpressionList
              (StarExpression
                (Whitespace " ")
                (Star "*"))))
          (FromClause
            (Whitespace " ")
            (KeywordFrom "FROM")
            (TableExpression
              (Whitespace " ")
              (Identifier "t"))))
        (RParen ")"))))
  (ReadOnlyClause
    (Whitespace " ")
    (KeywordWith "WITH")
    (Whitespace " ")
    (KeywordRead "READ")
    (Whitespace " ")
    (KeywordOnly "ONLY")))"#
  );
}

/// Oracle `CREATE TABLE t (...) FLASHBACK ARCHIVE fa1` total recall
#[test]
fn oracle__create_table__flashback_archive__should_parse() {
  assert_tree!(
    OracleDialect,
    "CREATE TABLE t (id NUMBER) FLASHBACK ARCHIVE fa1",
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
  (OracleFlashbackArchiveProperty
    (Whitespace " ")
    (KeywordFlashback "FLASHBACK")
    (Whitespace " ")
    (Identifier "ARCHIVE")
    (Whitespace " ")
    (Identifier "fa1")))"#
  );
}

/// Oracle `CREATE TABLE t (...) INMEMORY MEMCOMPRESS FOR QUERY` in-memory column store
///
/// Parses correctly: OracleInmemoryProperty node is produced
#[test]
fn oracle__create_table__inmemory__should_parse() {
  assert_tree!(
    OracleDialect,
    "CREATE TABLE t (id NUMBER) INMEMORY MEMCOMPRESS FOR QUERY",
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
  (OracleInmemoryProperty
    (Whitespace " ")
    (KeywordInmemory "INMEMORY")
    (Whitespace " ")
    (Identifier "MEMCOMPRESS")
    (Whitespace " ")
    (KeywordFor "FOR")
    (Whitespace " ")
    (KeywordQuery "QUERY")))"#
  );
}

/// Oracle `CREATE BLOCKCHAIN TABLE t (...)` blockchain table
#[test]
fn oracle__create_blockchain_table__should_parse() {
  assert_tree!(
    OracleDialect,
    "CREATE BLOCKCHAIN TABLE t (id NUMBER, data VARCHAR2(100)) NO DROP UNTIL 16 DAYS IDLE NO DELETE UNTIL 16 DAYS AFTER INSERT HASH ALGORITHM SHA2_512 VERSION v1",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordBlockchain "BLOCKCHAIN")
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
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (KeywordData "data")
    (DataType
      (Whitespace " ")
      (KeywordVarchar2 "VARCHAR2")
      (DataTypeParameter
        (LParen "(")
        (NumberLiteral
          (Number "100"))
        (RParen ")"))))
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
    (KeywordInsert "INSERT")
    (Whitespace " ")
    (Identifier "HASH")
    (Whitespace " ")
    (Identifier "ALGORITHM")
    (Whitespace " ")
    (Identifier "SHA2_512")
    (Whitespace " ")
    (Identifier "VERSION")
    (Whitespace " ")
    (Identifier "v1")))"#
  );
}
