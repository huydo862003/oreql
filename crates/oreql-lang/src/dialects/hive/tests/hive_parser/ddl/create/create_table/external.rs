use super::*;

#[test]
fn hive__create_table__external__should_parse() {
  assert_tree!(
    HiveDialect,
    r#"CREATE EXTERNAL TABLE t (id INT) LOCATION '/data/t'"#,
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordExternal "EXTERNAL")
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
  (LocationProperty
    (Whitespace " ")
    (KeywordLocation "LOCATION")
    (StringLiteral
      (Whitespace " ")
      (String "'/data/t'"))))"#
  );
}

#[test]
fn hive__create_table__external_with_partitioned_by__should_parse() {
  assert_tree!(
    HiveDialect,
    r#"CREATE EXTERNAL TABLE t (id INT) PARTITIONED BY (dt STRING) LOCATION '/data/t'"#,
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordExternal "EXTERNAL")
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
  (LocationProperty
    (Whitespace " ")
    (KeywordLocation "LOCATION")
    (StringLiteral
      (Whitespace " ")
      (String "'/data/t'"))))"#
  );
}
