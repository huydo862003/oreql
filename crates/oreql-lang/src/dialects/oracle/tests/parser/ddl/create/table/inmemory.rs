use super::*;

#[test]
fn oracle__create_table__inmemory_memcompress_priority__should_parse() {
  assert_tree!(
    OracleDialect,
    "CREATE TABLE t (id NUMBER) INMEMORY MEMCOMPRESS FOR QUERY PRIORITY HIGH",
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
    (KeywordQuery "QUERY")
    (Whitespace " ")
    (Identifier "PRIORITY")
    (Whitespace " ")
    (Identifier "HIGH")))"#
  );
}

/// Oracle `CREATE TABLE t (...) MEMOPTIMIZE FOR READ` in-memory optimization
#[test]
fn oracle__create_table__memoptimize() {
  assert_tree!(
    OracleDialect,
    "CREATE TABLE t (id NUMBER) MEMOPTIMIZE FOR READ",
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
  (OracleMemoptimizeProperty
    (Whitespace " ")
    (KeywordMemoptimize "MEMOPTIMIZE")
    (Whitespace " ")
    (KeywordFor "FOR")
    (Whitespace " ")
    (KeywordRead "READ")))"#
  );
}

/// Oracle `CREATE TABLE t (...) ROW ARCHIVAL` ILM row-level archival
#[test]
fn oracle__create_table__row_archival() {
  assert_tree!(
    OracleDialect,
    "CREATE TABLE t (id NUMBER) ROW ARCHIVAL",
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
  (OracleRowArchivalProperty
    (Whitespace " ")
    (KeywordRow "ROW")
    (Whitespace " ")
    (KeywordArchival "ARCHIVAL")))"#
  );
}

/// Oracle `CREATE TABLE t (...) ILM ADD POLICY` Automatic Data Optimization
#[test]
fn oracle__create_table__ilm__should_parse() {
  assert_tree!(
    OracleDialect,
    "CREATE TABLE t (id NUMBER) ILM ADD POLICY ROW STORE COMPRESS ADVANCED ROW AFTER 30 DAYS OF NO MODIFICATION",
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
  (OracleIlmProperty
    (Whitespace " ")
    (KeywordIlm "ILM")
    (Whitespace " ")
    (KeywordAdd "ADD")
    (Whitespace " ")
    (Identifier "POLICY")
    (Whitespace " ")
    (KeywordRow "ROW")
    (Whitespace " ")
    (Identifier "STORE")
    (Whitespace " ")
    (KeywordCompress "COMPRESS")
    (Whitespace " ")
    (Identifier "ADVANCED")
    (Whitespace " ")
    (KeywordRow "ROW")
    (Whitespace " ")
    (KeywordAfter "AFTER")
    (Whitespace " ")
    (Number "30")
    (Whitespace " ")
    (Identifier "DAYS")
    (Whitespace " ")
    (KeywordOf "OF")
    (Whitespace " ")
    (KeywordNo "NO")
    (Whitespace " ")
    (Identifier "MODIFICATION")))"#
  );
}

/// Oracle `ILM ADD POLICY TIER TO ts [READ ONLY] SEGMENT AFTER n MONTHS OF NO ACCESS`
#[test]
fn oracle__create_table__ilm_tier_to__should_parse() {
  assert_tree!(
    OracleDialect,
    "CREATE TABLE t (id NUMBER) ILM ADD POLICY TIER TO ts_data SEGMENT AFTER 6 MONTHS OF NO ACCESS",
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
  (OracleIlmProperty
    (Whitespace " ")
    (KeywordIlm "ILM")
    (Whitespace " ")
    (KeywordAdd "ADD")
    (Whitespace " ")
    (Identifier "POLICY")
    (Whitespace " ")
    (Identifier "TIER")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (Identifier "ts_data")
    (Whitespace " ")
    (Identifier "SEGMENT")
    (Whitespace " ")
    (KeywordAfter "AFTER")
    (Whitespace " ")
    (Number "6")
    (Whitespace " ")
    (Identifier "MONTHS")
    (Whitespace " ")
    (KeywordOf "OF")
    (Whitespace " ")
    (KeywordNo "NO")
    (Whitespace " ")
    (KeywordAccess "ACCESS")))"#
  );
}

/// Oracle `CREATE TABLE t (...) ATTRIBUTE CLUSTERING BY (cols)` attribute clustering
#[test]
fn oracle__create_table__attribute_clustering() {
  assert_tree!(
    OracleDialect,
    "CREATE TABLE t (id NUMBER) ATTRIBUTE CLUSTERING BY (id)",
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
  (OracleAttributeClusteringProperty
    (Whitespace " ")
    (KeywordAttribute "ATTRIBUTE")
    (Whitespace " ")
    (KeywordClustering "CLUSTERING")
    (Whitespace " ")
    (KeywordBy "BY")
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (Identifier "id")
      (RParen ")"))))"#
  );
}

/// Oracle `CREATE TABLE t (...) LOGICAL REPLICATION ENABLED` logical replication
#[test]
fn oracle__create_table__logical_replication() {
  assert_tree!(
    OracleDialect,
    "CREATE TABLE t (id NUMBER) LOGICAL REPLICATION ENABLED",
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
  (OracleLogicalReplicationProperty
    (Whitespace " ")
    (KeywordLogical "LOGICAL")
    (Whitespace " ")
    (KeywordReplication "REPLICATION")
    (Whitespace " ")
    (KeywordEnabled "ENABLED")))"#
  );
}
