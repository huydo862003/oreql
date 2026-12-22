use super::*;

/// Spark CREATE TABLE ... TBLPROPERTIES ('key'='val'): parsed as TablePropertiesProperty
#[test]
fn spark__create_table__tblproperties__should_parse() {
  assert_tree!(
    SparkDialect,
    "CREATE TABLE t (id INT) TBLPROPERTIES ('key'='val')",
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
  (TablePropertiesProperty
    (Whitespace " ")
    (KeywordTblproperties "TBLPROPERTIES")
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (BinaryExpression
        (StringLiteral
          (String "'key'"))
        (Operator
          (Eq "="))
        (StringLiteral
          (String "'val'")))
      (RParen ")"))))"#
  );
}

/// Spark CREATE TABLE t ... CLUSTERED BY (col) INTO n BUCKETS
#[test]
fn spark__create_table__clustered_by__should_parse() {
  assert_tree!(
    SparkDialect,
    "CREATE TABLE t (id INT) CLUSTERED BY (id) INTO 4 BUCKETS",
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
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (Identifier "id")
      (RParen ")"))
    (Whitespace " ")
    (KeywordInto "INTO")
    (NumberLiteral
      (Whitespace " ")
      (Number "4"))
    (Whitespace " ")
    (KeywordBuckets "BUCKETS")))"#
  );
}

/// Spark TABLESAMPLE (BUCKET b OUT OF n ON col): bucket sampling
#[test]
fn spark__select__tablesample_bucket__should_parse() {
  assert_tree!(
    SparkDialect,
    "SELECT * FROM t TABLESAMPLE (BUCKET 1 OUT OF 4 ON col)",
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
      (TableSampleExpression
        (Whitespace " ")
        (Identifier "t")
        (TableSampleClause
          (Whitespace " ")
          (KeywordTableSample "TABLESAMPLE")
          (Whitespace " ")
          (LParen "(")
          (BucketSampleClause
            (KeywordBucket "BUCKET")
            (NumberLiteral
              (Whitespace " ")
              (Number "1"))
            (Whitespace " ")
            (KeywordOut "OUT")
            (Whitespace " ")
            (KeywordOf "OF")
            (NumberLiteral
              (Whitespace " ")
              (Number "4"))
            (Whitespace " ")
            (KeywordOn "ON")
            (Whitespace " ")
            (Identifier "col"))
          (RParen ")"))))))"#
  );
}

/// Spark `CREATE TABLE ... USING parquet OPTIONS ('key' 'value')`: space-separated key-value pairs
#[test]
fn spark__create_table__with_options__should_parse() {
  assert_tree!(
    SparkDialect,
    "CREATE TABLE events USING parquet OPTIONS ('path' '/data')",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "events")
  (UsingProperty
    (Whitespace " ")
    (KeywordUsing "USING")
    (Whitespace " ")
    (Identifier "parquet"))
  (OptionsProperty
    (Whitespace " ")
    (KeywordOptions "OPTIONS")
    (Whitespace " ")
    (LParen "(")
    (StringLiteral
      (String "'path'"))
    (StringLiteral
      (Whitespace " ")
      (String "'/data'"))
    (RParen ")")))"#
  );
}
