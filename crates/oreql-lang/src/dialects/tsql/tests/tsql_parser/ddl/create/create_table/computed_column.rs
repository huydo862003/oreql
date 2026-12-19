use super::*;

#[test]
fn tsql__create_table__computed_column_persisted__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE TABLE t (a INT, b AS (a * 2) PERSISTED)",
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
    (Identifier "a")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "b")
    (DataType)
    (GeneratedExpressionConstraint
      (Whitespace " ")
      (KeywordAs "AS")
      (ParenExpression
        (Whitespace " ")
        (LParen "(")
        (BinaryExpression
          (Identifier "a")
          (Operator
            (Whitespace " ")
            (Star "*"))
          (NumberLiteral
            (Whitespace " ")
            (Number "2")))
        (RParen ")")))
    (Whitespace " ")
    (KeywordPersisted "PERSISTED"))
  (RParen ")"))"#
  );
}
