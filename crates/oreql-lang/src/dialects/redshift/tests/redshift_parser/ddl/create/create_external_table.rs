use super::*;

#[test]
fn redshift__create_external_table__basic__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE EXTERNAL TABLE s.t (id INT, name VARCHAR) STORED AS PARQUET LOCATION 's3://bucket/path/'",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordExternal "EXTERNAL")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (DotExpression
    (Whitespace " ")
    (Identifier "s")
    (Dot ".")
    (Identifier "t"))
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "name")
    (DataType
      (Whitespace " ")
      (KeywordVarchar "VARCHAR")))
  (RParen ")")
  (Whitespace " ")
  (KeywordStoredAs "STORED AS")
  (Whitespace " ")
  (Identifier "PARQUET")
  (Whitespace " ")
  (KeywordLocation "LOCATION")
  (Whitespace " ")
  (String "'s3://bucket/path/'"))"#
  );
}

#[test]
fn redshift__create_external_table__partitioned_by__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE EXTERNAL TABLE s.t (id INT, dt VARCHAR) PARTITIONED BY (year INT, month INT) STORED AS PARQUET LOCATION 's3://bucket/'",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordExternal "EXTERNAL")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (DotExpression
    (Whitespace " ")
    (Identifier "s")
    (Dot ".")
    (Identifier "t"))
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "dt")
    (DataType
      (Whitespace " ")
      (KeywordVarchar "VARCHAR")))
  (RParen ")")
  (PartitionByProperty
    (Whitespace " ")
    (KeywordPartitionedBy "PARTITIONED BY")
    (Whitespace " ")
    (LParen "(")
    (ColumnDefinition
      (Identifier "year")
      (DataType
        (Whitespace " ")
        (KeywordInt "INT")))
    (Comma ",")
    (ColumnDefinition
      (Whitespace " ")
      (Identifier "month")
      (DataType
        (Whitespace " ")
        (KeywordInt "INT")))
    (RParen ")"))
  (Whitespace " ")
  (KeywordStoredAs "STORED AS")
  (Whitespace " ")
  (Identifier "PARQUET")
  (Whitespace " ")
  (KeywordLocation "LOCATION")
  (Whitespace " ")
  (String "'s3://bucket/'"))"#
  );
}

#[test]
fn redshift__create_external_table__stored_as_orc__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE EXTERNAL TABLE s.t (id INT) STORED AS ORC LOCATION 's3://bucket/'",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordExternal "EXTERNAL")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (DotExpression
    (Whitespace " ")
    (Identifier "s")
    (Dot ".")
    (Identifier "t"))
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (RParen ")")
  (Whitespace " ")
  (KeywordStoredAs "STORED AS")
  (Whitespace " ")
  (Identifier "ORC")
  (Whitespace " ")
  (KeywordLocation "LOCATION")
  (Whitespace " ")
  (String "'s3://bucket/'"))"#
  );
}

#[test]
fn redshift__create_external_table__row_format_serde__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE EXTERNAL TABLE s.t (id INT) ROW FORMAT SERDE 'org.apache.hadoop.hive.serde2.lazy.LazySimpleSerDe' STORED AS TEXTFILE LOCATION 's3://bucket/'",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordExternal "EXTERNAL")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (DotExpression
    (Whitespace " ")
    (Identifier "s")
    (Dot ".")
    (Identifier "t"))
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
    (Whitespace " ")
    (String "'org.apache.hadoop.hive.serde2.lazy.LazySimpleSerDe'"))
  (Whitespace " ")
  (KeywordStoredAs "STORED AS")
  (Whitespace " ")
  (Identifier "TEXTFILE")
  (Whitespace " ")
  (KeywordLocation "LOCATION")
  (Whitespace " ")
  (String "'s3://bucket/'"))"#
  );
}

#[test]
fn redshift__create_external_table__serdeproperties__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE EXTERNAL TABLE s.t (id INT) ROW FORMAT SERDE 'org.serde' WITH SERDEPROPERTIES ('field.delim'=',') LOCATION 's3://bucket/'",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordExternal "EXTERNAL")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (DotExpression
    (Whitespace " ")
    (Identifier "s")
    (Dot ".")
    (Identifier "t"))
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
    (Whitespace " ")
    (String "'org.serde'")
    (Whitespace " ")
    (KeywordWith "WITH")
    (Whitespace " ")
    (KeywordSerdeproperties "SERDEPROPERTIES")
    (Whitespace " ")
    (LParen "(")
    (String "'field.delim'")
    (Eq "=")
    (String "','")
    (RParen ")"))
  (Whitespace " ")
  (KeywordLocation "LOCATION")
  (Whitespace " ")
  (String "'s3://bucket/'"))"#
  );
}

#[test]
fn redshift__create_external_table__table_properties__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE EXTERNAL TABLE s.t (id INT) STORED AS PARQUET LOCATION 's3://bucket/' TABLE PROPERTIES ('numRows'='100')",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordExternal "EXTERNAL")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (DotExpression
    (Whitespace " ")
    (Identifier "s")
    (Dot ".")
    (Identifier "t"))
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (RParen ")")
  (Whitespace " ")
  (KeywordStoredAs "STORED AS")
  (Whitespace " ")
  (Identifier "PARQUET")
  (Whitespace " ")
  (KeywordLocation "LOCATION")
  (Whitespace " ")
  (String "'s3://bucket/'")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "PROPERTIES")
  (Whitespace " ")
  (LParen "(")
  (BinaryExpression
    (StringLiteral
      (String "'numRows'"))
    (Operator
      (Eq "="))
    (StringLiteral
      (String "'100'")))
  (RParen ")"))"#
  );
}
