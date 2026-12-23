use super::*;

#[test]
fn hive__create_table__partitioned_by__should_parse() {
  assert_tree!(
    HiveDialect,
    r#"CREATE TABLE t (id INT) PARTITIONED BY (dt STRING, region STRING)"#,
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
  (PartitionByProperty
    (Whitespace " ")
    (KeywordPartitionedBy "PARTITIONED BY")
    (Whitespace " ")
    (LParen "(")
    (ColumnDefinition
      (Identifier "dt")
      (DataType
        (Whitespace " ")
        (KeywordString "STRING")))
    (Comma ",")
    (ColumnDefinition
      (Whitespace " ")
      (Identifier "region")
      (DataType
        (Whitespace " ")
        (KeywordString "STRING")))
    (RParen ")")))"#
  );
}

#[test]
fn hive__create_table__partitioned_stored_as__should_parse() {
  assert_tree!(
    HiveDialect,
    r#"CREATE TABLE t (id INT) PARTITIONED BY (dt STRING) STORED AS PARQUET"#,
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
  (PartitionByProperty
    (Whitespace " ")
    (KeywordPartitionedBy "PARTITIONED BY")
    (Whitespace " ")
    (LParen "(")
    (ColumnDefinition
      (Identifier "dt")
      (DataType
        (Whitespace " ")
        (KeywordString "STRING")))
    (RParen ")"))
  (StoredAsProperty
    (Whitespace " ")
    (KeywordStored "STORED")
    (Whitespace " ")
    (KeywordAs "AS")
    (Whitespace " ")
    (Identifier "PARQUET")))"#
  );
}

#[test]
fn hive__create_table__clustered_by_sorted_by__should_parse() {
  assert_tree!(
    HiveDialect,
    r#"CREATE TABLE t (id INT) CLUSTERED BY (id) SORTED BY (id ASC) INTO 4 BUCKETS"#,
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
  (ClusteredByProperty
    (Whitespace " ")
    (KeywordClusteredBy "CLUSTERED BY")
    (Whitespace " ")
    (LParen "(")
    (Identifier "id")
    (RParen ")")
    (Whitespace " ")
    (KeywordSortedBy "SORTED BY")
    (Whitespace " ")
    (LParen "(")
    (OrderedExpression
      (Identifier "id")
      (Whitespace " ")
      (KeywordAsc "ASC"))
    (RParen ")")
    (Whitespace " ")
    (KeywordInto "INTO")
    (NumberLiteral
      (Whitespace " ")
      (Number "4"))
    (Whitespace " ")
    (KeywordBuckets "BUCKETS")))"#
  );
}

#[test]
fn hive__create_table__skewed_by__should_parse() {
  assert_tree!(
    HiveDialect,
    r#"CREATE TABLE t (id INT) SKEWED BY (id) ON (1, 2) STORED AS DIRECTORIES"#,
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
  (SkewedByProperty
    (Whitespace " ")
    (KeywordSkewed "SKEWED")
    (Whitespace " ")
    (KeywordBy "BY")
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (Identifier "id")
      (RParen ")"))
    (Whitespace " ")
    (KeywordOn "ON")
    (TupleExpression
      (Whitespace " ")
      (LParen "(")
      (NumberLiteral
        (Number "1"))
      (Comma ",")
      (NumberLiteral
        (Whitespace " ")
        (Number "2"))
      (RParen ")"))
    (Whitespace " ")
    (KeywordStored "STORED")
    (Whitespace " ")
    (KeywordAs "AS")
    (Whitespace " ")
    (KeywordDirectories "DIRECTORIES")))"#
  );
}
