use super::*;

#[test]
fn hive__create_table__as_select__should_parse() {
  assert_tree!(
    HiveDialect,
    r#"CREATE TABLE t AS SELECT id FROM src"#,
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordAs "AS")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (Whitespace " ")
        (Identifier "id")))
    (FromClause
      (Whitespace " ")
      (KeywordFrom "FROM")
      (TableExpression
        (Whitespace " ")
        (Identifier "src")))))"#
  );
}

#[test]
fn hive__create_table__as_select_with_properties__should_parse() {
  assert_tree!(
    HiveDialect,
    r#"CREATE TABLE t STORED AS PARQUET AS SELECT id FROM src"#,
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (StoredAsProperty
    (Whitespace " ")
    (KeywordStored "STORED")
    (Whitespace " ")
    (KeywordAs "AS")
    (Whitespace " ")
    (Identifier "PARQUET"))
  (Whitespace " ")
  (KeywordAs "AS")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (Whitespace " ")
        (Identifier "id")))
    (FromClause
      (Whitespace " ")
      (KeywordFrom "FROM")
      (TableExpression
        (Whitespace " ")
        (Identifier "src")))))"#
  );
}
