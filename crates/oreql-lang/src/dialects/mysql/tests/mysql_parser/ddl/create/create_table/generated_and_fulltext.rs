use super::*;

#[test]
fn mysql__create_table__generated_always_stored__should_parse() {
  assert_tree!(
    MysqlDialect,
    "CREATE TABLE t (id INT AUTO_INCREMENT PRIMARY KEY, c INT GENERATED ALWAYS AS (id * 2) STORED)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT"))
    (AutoIncrementConstraint
      (Whitespace " ")
      (KeywordAutoIncrement "AUTO_INCREMENT"))
    (PrimaryKeyConstraint
      (Whitespace " ")
      (KeywordPrimaryKey "PRIMARY KEY")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "c")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT"))
    (GeneratedExpressionConstraint
      (Whitespace " ")
      (KeywordGenerated "GENERATED")
      (Whitespace " ")
      (KeywordAlways "ALWAYS")
      (Whitespace " ")
      (KeywordAs "AS")
      (ParenExpression
        (Whitespace " ")
        (LParen "(")
        (BinaryExpression
          (Identifier "id")
          (Operator
            (Whitespace " ")
            (Star "*"))
          (NumberLiteral
            (Whitespace " ")
            (Number "2")))
        (RParen ")"))
      (Whitespace " ")
      (KeywordStored "STORED")))
  (RParen ")"))"#
  );
}

#[test]
fn mysql__create_table__inline_fulltext_index__should_parse() {
  assert_tree!(
    MysqlDialect,
    "CREATE TABLE docs (id INT PRIMARY KEY, body TEXT, FULLTEXT INDEX ft_body (body))",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "docs"))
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
      (ColumnReference
        (Identifier "body")))
    (RParen ")"))
  (RParen ")"))"#
  );
}

#[test]
fn mysql__create_table__generated_virtual_and_as_shorthand__should_parse() {
  assert_tree!(
    MysqlDialect,
    "CREATE TABLE t (id INT, v INT GENERATED ALWAYS AS (id * 2) VIRTUAL, s INT AS (id + 1) STORED)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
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
    (Identifier "v")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT"))
    (GeneratedExpressionConstraint
      (Whitespace " ")
      (KeywordGenerated "GENERATED")
      (Whitespace " ")
      (KeywordAlways "ALWAYS")
      (Whitespace " ")
      (KeywordAs "AS")
      (ParenExpression
        (Whitespace " ")
        (LParen "(")
        (BinaryExpression
          (Identifier "id")
          (Operator
            (Whitespace " ")
            (Star "*"))
          (NumberLiteral
            (Whitespace " ")
            (Number "2")))
        (RParen ")"))
      (Whitespace " ")
      (KeywordVirtual "VIRTUAL")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "s")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT"))
    (GeneratedExpressionConstraint
      (Whitespace " ")
      (KeywordAs "AS")
      (ParenExpression
        (Whitespace " ")
        (LParen "(")
        (BinaryExpression
          (Identifier "id")
          (Operator
            (Whitespace " ")
            (Plus "+"))
          (NumberLiteral
            (Whitespace " ")
            (Number "1")))
        (RParen ")"))
      (Whitespace " ")
      (KeywordStored "STORED")))
  (RParen ")"))"#
  );
}
