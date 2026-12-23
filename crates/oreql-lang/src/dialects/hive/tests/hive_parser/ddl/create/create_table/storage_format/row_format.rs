use super::*;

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
fn hive__create_table__row_format_serde_with_stored_as__should_parse() {
  assert_tree!(
    HiveDialect,
    r#"CREATE TABLE t (id INT) ROW FORMAT SERDE 'org.apache.hive.hcatalog.data.JsonSerDe' STORED AS ORC"#,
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
      (String "'org.apache.hive.hcatalog.data.JsonSerDe'")))
  (StoredAsProperty
    (Whitespace " ")
    (KeywordStored "STORED")
    (Whitespace " ")
    (KeywordAs "AS")
    (Whitespace " ")
    (Identifier "ORC")))"#
  );
}
