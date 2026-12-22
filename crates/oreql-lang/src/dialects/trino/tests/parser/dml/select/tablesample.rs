use super::*;

/// Trino TABLESAMPLE SYSTEM(percentage) clause: block-level sampling without row-level randomness
#[test]
fn trino__select__tablesample_system__should_parse() {
  assert_tree!(
    TrinoDialect,
    "SELECT * FROM t TABLESAMPLE SYSTEM (10)",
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
          (Identifier "SYSTEM")
          (Whitespace " ")
          (LParen "(")
          (NumberLiteral
            (Number "10"))
          (RParen ")"))))))"#
  );
}

/// Trino TABLESAMPLE BERNOULLI(percentage) clause on FROM table
#[test]
fn trino__select__tablesample_bernoulli__should_parse() {
  assert_tree!(
    TrinoDialect,
    "SELECT * FROM t TABLESAMPLE BERNOULLI (10)",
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
          (RParen ")"))))))"#
  );
}
