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
    (KeywordPartitionBy "PARTITIONED BY")
    (Whitespace " ")
    (LParen "(")
    (ColumnDefinition
      (Identifier "dt")
      (DataType
        (Whitespace " ")
        (KeywordText "STRING")))
    (Comma ",")
    (ColumnDefinition
      (Whitespace " ")
      (Identifier "region")
      (DataType
        (Whitespace " ")
        (KeywordText "STRING")))
    (RParen ")")))"#
  );
}

#[test]
fn hive__create_table__stored_as__should_parse() {
  assert_tree!(
    HiveDialect,
    r#"CREATE TABLE t (id INT) STORED AS PARQUET"#,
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
    (KeywordPartitionBy "PARTITIONED BY")
    (Whitespace " ")
    (LParen "(")
    (ColumnDefinition
      (Identifier "dt")
      (DataType
        (Whitespace " ")
        (KeywordText "STRING")))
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
fn hive__create_table__row_format_delimited__should_parse() {
  assert_tree!(
    HiveDialect,
    r#"CREATE TABLE t (id INT) ROW FORMAT DELIMITED FIELDS TERMINATED BY ','"#,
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
  (RowFormatProperty
    (Whitespace " ")
    (KeywordRowFormat "ROW FORMAT")
    (Whitespace " ")
    (KeywordDelimited "DELIMITED")
    (Whitespace " ")
    (KeywordFields "FIELDS")
    (Whitespace " ")
    (KeywordTerminated "TERMINATED")
    (Whitespace " ")
    (KeywordBy "BY")
    (StringLiteral
      (Whitespace " ")
      (String "','"))))"#
  );
}

#[test]
fn hive__create_table__row_format_serde__should_parse() {
  assert_tree!(
    HiveDialect,
    r#"CREATE TABLE t (id INT) ROW FORMAT SERDE 'org.apache.hadoop.hive.serde2.OpenCSVSerde'"#,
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
  (RowFormatProperty
    (Whitespace " ")
    (KeywordRowFormat "ROW FORMAT")
    (Whitespace " ")
    (KeywordSerde "SERDE")
    (StringLiteral
      (Whitespace " ")
      (String "'org.apache.hadoop.hive.serde2.OpenCSVSerde'"))))"#
  );
}

#[test]
fn hive__create_table__serde_with_properties__should_parse() {
  assert_tree!(
    HiveDialect,
    r#"CREATE TABLE t (id INT) ROW FORMAT SERDE 'org.apache.hive.hcatalog.data.JsonSerDe' WITH SERDEPROPERTIES ('serialization.format'='1')"#,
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
  (RowFormatProperty
    (Whitespace " ")
    (KeywordRowFormat "ROW FORMAT")
    (Whitespace " ")
    (KeywordSerde "SERDE")
    (StringLiteral
      (Whitespace " ")
      (String "'org.apache.hive.hcatalog.data.JsonSerDe'"))
    (Whitespace " ")
    (KeywordWith "WITH")
    (Whitespace " ")
    (KeywordSerdeproperties "SERDEPROPERTIES")
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (BinaryExpression
        (StringLiteral
          (String "'serialization.format'"))
        (Operator
          (Eq "="))
        (StringLiteral
          (String "'1'")))
      (RParen ")"))))"#
  );
}

#[test]
fn hive__create_table__inputformat__should_parse() {
  assert_tree!(
    HiveDialect,
    r#"CREATE TABLE t (id INT) INPUTFORMAT 'org.apache.hadoop.mapred.TextInputFormat' OUTPUTFORMAT 'org.apache.hadoop.hive.ql.io.HiveIgnoreKeyTextOutputFormat'"#,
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
  (InputformatProperty
    (Whitespace " ")
    (KeywordInputformat "INPUTFORMAT")
    (StringLiteral
      (Whitespace " ")
      (String "'org.apache.hadoop.mapred.TextInputFormat'"))
    (Whitespace " ")
    (KeywordOutputformat "OUTPUTFORMAT")
    (StringLiteral
      (Whitespace " ")
      (String "'org.apache.hadoop.hive.ql.io.HiveIgnoreKeyTextOutputFormat'"))))"#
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
    (KeywordSortBy "SORTED BY")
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
