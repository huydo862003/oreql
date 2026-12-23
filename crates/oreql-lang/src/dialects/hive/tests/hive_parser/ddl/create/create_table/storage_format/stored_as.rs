use super::*;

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
