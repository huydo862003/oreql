use super::*;

#[test]
fn tsql__create_table__graph_node_edge__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE TABLE dbo.Person (id INT PRIMARY KEY) AS NODE; CREATE TABLE dbo.Likes (since DATE) AS EDGE",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "dbo")
    (Dot ".")
    (Identifier "Person"))
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT"))
    (PrimaryKeyConstraint
      (Whitespace " ")
      (KeywordPrimaryKey "PRIMARY KEY")))
  (RParen ")")
  (Whitespace " ")
  (KeywordAs "AS")
  (TableReference
    (Whitespace " ")
    (Identifier "NODE")))"#
  );
}
