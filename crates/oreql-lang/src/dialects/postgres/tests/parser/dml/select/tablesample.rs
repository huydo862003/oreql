use super::*;

#[test]
fn postgres__select__tablesample_bernoulli_repeatable__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SELECT * FROM t TABLESAMPLE BERNOULLI (10) REPEATABLE (42)",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (StarExpression
        (Whitespace " ")
        (Star "*"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (TableSampleExpression
        (Whitespace " ")
        (Identifier "t")
        (TableSampleClause
          (Whitespace " ")
          (KeywordTableSample "TABLESAMPLE")
          (Whitespace " ")
          (Identifier "BERNOULLI")
          (Whitespace " ")
          (LParen "(")
          (NumberLiteral
            (Number "10"))
          (RParen ")")
          (Whitespace " ")
          (KeywordRepeatable "REPEATABLE")
          (Whitespace " ")
          (LParen "(")
          (NumberLiteral
            (Number "42"))
          (RParen ")"))))))"#
  );
}

#[test]
fn postgres__select__tablesample_system_repeatable__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SELECT * FROM t TABLESAMPLE SYSTEM (5) REPEATABLE (42)",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (StarExpression
        (Whitespace " ")
        (Star "*"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (TableSampleExpression
        (Whitespace " ")
        (Identifier "t")
        (TableSampleClause
          (Whitespace " ")
          (KeywordTableSample "TABLESAMPLE")
          (Whitespace " ")
          (KeywordSystem "SYSTEM")
          (Whitespace " ")
          (LParen "(")
          (NumberLiteral
            (Number "5"))
          (RParen ")")
          (Whitespace " ")
          (KeywordRepeatable "REPEATABLE")
          (Whitespace " ")
          (LParen "(")
          (NumberLiteral
            (Number "42"))
          (RParen ")"))))))"#
  );
}
