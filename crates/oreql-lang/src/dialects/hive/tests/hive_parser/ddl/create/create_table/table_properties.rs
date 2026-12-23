use super::*;

#[test]
fn hive__create_table__location__should_parse() {
  assert_tree!(
    HiveDialect,
    r#"CREATE TABLE t (id INT) LOCATION '/data/t'"#,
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
    r#"CREATE TABLE t (id INT) TBLPROPERTIES ('transactional'='true')"#,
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
          (String "'transactional'"))
        (Operator
          (Eq "="))
        (StringLiteral
          (String "'true'")))
      (RParen ")"))))"#
  );
}

#[test]
fn hive__create_table__full_properties__should_parse() {
  assert_tree!(
    HiveDialect,
    r#"CREATE TABLE t (id INT) PARTITIONED BY (dt STRING) STORED AS ORC LOCATION '/data/t' TBLPROPERTIES ('orc.compress'='SNAPPY')"#,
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
    (Identifier "ORC"))
  (LocationProperty
    (Whitespace " ")
    (KeywordLocation "LOCATION")
    (StringLiteral
      (Whitespace " ")
      (String "'/data/t'")))
  (TablePropertiesProperty
    (Whitespace " ")
    (KeywordTblproperties "TBLPROPERTIES")
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (BinaryExpression
        (StringLiteral
          (String "'orc.compress'"))
        (Operator
          (Eq "="))
        (StringLiteral
          (String "'SNAPPY'")))
      (RParen ")"))))"#
  );
}
