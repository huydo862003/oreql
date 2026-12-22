use super::*;

#[test]
fn hive__create_table__if_not_exists__should_parse() {
  assert_tree!(
    HiveDialect,
    "CREATE TABLE IF NOT EXISTS t (id INT)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (IfNotExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordNot "NOT")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (  (Identifier "t"
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (RParen ")"))"#
  );
}

#[test]
fn hive__create_table__column_comment__should_parse() {
  assert_tree!(
    HiveDialect,
    "CREATE TABLE t (id INT COMMENT 'primary key')",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (  (Identifier "t"
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT"))
    (CommentConstraint
      (Whitespace " ")
      (KeywordComment "COMMENT")
      (StringLiteral
        (Whitespace " ")
        (String "'primary key'"))))
  (RParen ")"))"#
  );
}

#[test]
fn hive__create_table__table_comment__should_parse() {
  assert_tree!(
    HiveDialect,
    "CREATE TABLE t (id INT) COMMENT 'my table'",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (  (Identifier "t"
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (RParen ")")
  (CommentProperty
    (Whitespace " ")
    (KeywordComment "COMMENT")
    (StringLiteral
      (Whitespace " ")
      (String "'my table'"))))"#
  );
}

#[test]
fn hive__create_table__array_type__should_parse() {
  assert_tree!(
    HiveDialect,
    "CREATE TABLE t (tags ARRAY<STRING>)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (  (Identifier "t"
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "tags")
    (DataType
      (Whitespace " ")
      (KeywordArray "ARRAY")
      (Lt "<")
      (DataType
        (KeywordText "STRING"))
      (Gt ">")))
  (RParen ")"))"#
  );
}

#[test]
fn hive__create_table__map_type__should_parse() {
  assert_tree!(
    HiveDialect,
    "CREATE TABLE t (props MAP<STRING, INT>)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (  (Identifier "t"
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "props")
    (DataType
      (Whitespace " ")
      (KeywordMap "MAP")
      (Lt "<")
      (DataType
        (KeywordText "STRING"))
      (Comma ",")
      (DataType
        (Whitespace " ")
        (KeywordInt "INT"))
      (Gt ">")))
  (RParen ")"))"#
  );
}

#[test]
fn hive__create_table__struct_type__should_parse() {
  assert_tree!(
    HiveDialect,
    "CREATE TABLE t (addr STRUCT<city:STRING, zip:INT>)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (  (Identifier "t"
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "addr")
    (DataType
      (Whitespace " ")
      (KeywordStruct "STRUCT")
      (Lt "<")
      (DataType
        (Identifier "city"))))
  (ErrorNode
    (Colon ":")
    (KeywordText "STRING"))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "zip")
    (DataType))
  (ErrorNode
    (Colon ":")
    (KeywordInt "INT")
    (Gt ">"))
  (RParen ")"))"#
  );
}

#[test]
fn hive__create_table__partitioned_stored_as__should_parse() {
  assert_tree!(
    HiveDialect,
    "CREATE TABLE t (id INT) PARTITIONED BY (dt STRING) STORED AS PARQUET",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (  (Identifier "t"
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
fn hive__create_table__basic__should_parse() {
  assert_tree!(
    HiveDialect,
    "CREATE TABLE t (id INT, name STRING)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (  (Identifier "t"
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
      (KeywordText "STRING")))
  (RParen ")"))"#
  );
}

#[test]
fn hive__create_table__partitioned_by__should_parse() {
  assert_tree!(
    HiveDialect,
    "CREATE TABLE t (id INT) PARTITIONED BY (dt STRING, region STRING)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (  (Identifier "t"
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
    "CREATE TABLE t (id INT) STORED AS PARQUET",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (  (Identifier "t"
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
fn hive__create_table__row_format_delimited__should_parse() {
  assert_tree!(
    HiveDialect,
    "CREATE TABLE t (id INT) ROW FORMAT DELIMITED FIELDS TERMINATED BY ','",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (  (Identifier "t"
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
    "CREATE TABLE t (id INT) ROW FORMAT SERDE 'org.apache.hadoop.hive.serde2.OpenCSVSerde'",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (  (Identifier "t"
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
fn hive__create_table__location__should_parse() {
  assert_tree!(
    HiveDialect,
    "CREATE TABLE t (id INT) LOCATION '/data/t'",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (  (Identifier "t"
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (RParen ")")
  (LocationProperty
    (Whitespace " ")
    (KeywordLocation "LOCATION")
    (StringLiteral
      (Whitespace " ")
      (String "'/data/t'"))))"#
  );
}

#[test]
fn hive__create_table__tblproperties__should_parse() {
  assert_tree!(
    HiveDialect,
    "CREATE TABLE t (id INT) TBLPROPERTIES ('transactional'='true')",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (  (Identifier "t"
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
          (String "'transactional'"))
        (Operator
          (Eq "="))
        (StringLiteral
          (String "'true'")))
      (RParen ")"))))"#
  );
}

#[test]
fn hive__create_table__external__should_parse() {
  assert_tree!(
    HiveDialect,
    "CREATE EXTERNAL TABLE t (id INT) LOCATION '/data/t'",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordExternal "EXTERNAL")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (  (Identifier "t"
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (RParen ")")
  (LocationProperty
    (Whitespace " ")
    (KeywordLocation "LOCATION")
    (StringLiteral
      (Whitespace " ")
      (String "'/data/t'"))))"#
  );
}

#[test]
fn hive__create_table__as_select__should_parse() {
  assert_tree!(
    HiveDialect,
    "CREATE TABLE t AS SELECT id FROM src",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (  (Identifier "t"
  (Whitespace " ")
  (KeywordAs "AS")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (      (Identifier "id")
    (FromClause
      (Whitespace " ")
      (KeywordFrom "FROM")
      (TableExpression
        (        (Identifier "src"))))"#
  );
}

#[test]
fn hive__create_table__skewed_by__should_parse() {
  assert_tree!(
    HiveDialect,
    "CREATE TABLE t (id INT) SKEWED BY (id) ON (1, 2) STORED AS DIRECTORIES",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (  (Identifier "t"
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

#[test]
fn hive__create_table__inputformat__should_parse() {
  assert_tree!(
    HiveDialect,
    "CREATE TABLE t (id INT) INPUTFORMAT 'org.apache.hadoop.mapred.TextInputFormat' OUTPUTFORMAT 'org.apache.hadoop.hive.ql.io.HiveIgnoreKeyTextOutputFormat'",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (  (Identifier "t"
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
fn hive__create_table__serde_with_properties__should_parse() {
  assert_tree!(
    HiveDialect,
    "CREATE TABLE t (id INT) ROW FORMAT SERDE 'org.apache.hive.hcatalog.data.JsonSerDe' WITH SERDEPROPERTIES ('serialization.format'='1')",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (  (Identifier "t"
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
fn hive__create_table__cluster_by_sort_by__should_parse() {
  assert_tree!(
    HiveDialect,
    "CREATE TABLE t (id INT) CLUSTERED BY (id) SORTED BY (id ASC) INTO 4 BUCKETS",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (  (Identifier "t"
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
