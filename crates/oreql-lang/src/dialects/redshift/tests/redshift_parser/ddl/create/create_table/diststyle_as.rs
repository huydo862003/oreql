use super::*;

#[test]
fn redshift__create_table__diststyle_all__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE TABLE t (id INT) DISTSTYLE ALL",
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
  (DiststyleProperty
    (Whitespace " ")
    (KeywordDiststyle "DISTSTYLE")
    (Whitespace " ")
    (KeywordAll "ALL")))"#
  );
}

#[test]
fn redshift__create_table__as_with_distkey__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE TABLE t DISTKEY(id) AS SELECT id FROM src",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (DistKeyProperty
    (Whitespace " ")
    (KeywordDistkey "DISTKEY")
    (LParen "(")
    (Identifier "id")
    (RParen ")"))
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
