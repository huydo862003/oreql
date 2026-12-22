use super::*;

#[test]
fn tsql__select__generate_series__should_parse() {
  assert_tree!(
    TsqlDialect,
    "SELECT value FROM GENERATE_SERIES(1, 10, 2)",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (KeywordValue "value")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (CallExpression
        (Whitespace " ")
        (Identifier "GENERATE_SERIES")
        (LParen "(")
        (NumberLiteral
          (Number "1"))
        (Comma ",")
        (NumberLiteral
          (Whitespace " ")
          (Number "10"))
        (Comma ",")
        (NumberLiteral
          (Whitespace " ")
          (Number "2"))
        (RParen ")")))))"#
  );
}

#[test]
fn tsql__select__generate_series_schema_qualified__should_parse() {
  assert_tree!(
    TsqlDialect,
    "SELECT value FROM dbo.GENERATE_SERIES(1, 10, 2)",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (KeywordValue "value")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (CallExpression
        (DotExpression
          (Whitespace " ")
          (Identifier "dbo")
          (Dot ".")
          (Identifier "GENERATE_SERIES"))
        (LParen "(")
        (NumberLiteral
          (Number "1"))
        (Comma ",")
        (NumberLiteral
          (Whitespace " ")
          (Number "10"))
        (Comma ",")
        (NumberLiteral
          (Whitespace " ")
          (Number "2"))
        (RParen ")")))))"#
  );
}
