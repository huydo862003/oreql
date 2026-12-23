use super::*;

#[test]
fn mysql__create_table__inline_fulltext_index__should_parse() {
  assert_tree!(
    MysqlDialect,
    "CREATE TABLE docs (id INT PRIMARY KEY, body TEXT, FULLTEXT INDEX ft_body (body))",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "docs")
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
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "body")
    (DataType
      (Whitespace " ")
      (KeywordText "TEXT")))
  (Comma ",")
  (IndexDefinition
    (Whitespace " ")
    (KeywordFulltext "FULLTEXT")
    (Whitespace " ")
    (KeywordIndex "INDEX")
    (Whitespace " ")
    (Identifier "ft_body")
    (Whitespace " ")
    (LParen "(")
    (OrderedExpression
      (Identifier "body"))
    (RParen ")"))
  (RParen ")"))"#
  );
}
