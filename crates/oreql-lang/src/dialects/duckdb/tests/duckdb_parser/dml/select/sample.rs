use super::*;

#[test]
fn duckdb__select__sample__percent__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT * FROM t USING SAMPLE 10 PERCENT",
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
      (Whitespace " ")
      (Identifier "t")))
  (TableSampleClause
    (Whitespace " ")
    (KeywordUsing "USING")
    (Whitespace " ")
    (KeywordSample "SAMPLE")
    (NumberLiteral
      (Whitespace " ")
      (Number "10"))
    (Whitespace " ")
    (KeywordPercent "PERCENT")))"#
  );
}

#[test]
fn duckdb__select__sample__rows__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT * FROM t USING SAMPLE 100 ROWS",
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
      (Whitespace " ")
      (Identifier "t")))
  (TableSampleClause
    (Whitespace " ")
    (KeywordUsing "USING")
    (Whitespace " ")
    (KeywordSample "SAMPLE")
    (NumberLiteral
      (Whitespace " ")
      (Number "100"))
    (Whitespace " ")
    (KeywordRows "ROWS")))"#
  );
}

#[test]
fn duckdb__select__sample__reservoir__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT * FROM t USING SAMPLE reservoir(50 ROWS)",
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
      (Whitespace " ")
      (Identifier "t")))
  (TableSampleClause
    (Whitespace " ")
    (KeywordUsing "USING")
    (Whitespace " ")
    (KeywordSample "SAMPLE")
    (Whitespace " ")
    (KeywordReservoir "reservoir")
    (LParen "(")
    (NumberLiteral
      (Number "50"))
    (Whitespace " ")
    (KeywordRows "ROWS")
    (RParen ")")))"#
  );
}

#[test]
fn duckdb__select__sample__bernoulli__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT * FROM t USING SAMPLE bernoulli(10 PERCENT)",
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
      (Whitespace " ")
      (Identifier "t")))
  (TableSampleClause
    (Whitespace " ")
    (KeywordUsing "USING")
    (Whitespace " ")
    (KeywordSample "SAMPLE")
    (Whitespace " ")
    (KeywordBernoulli "bernoulli")
    (LParen "(")
    (NumberLiteral
      (Number "10"))
    (Whitespace " ")
    (KeywordPercent "PERCENT")
    (RParen ")")))"#
  );
}

#[test]
fn duckdb__select__tablesample__system__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT * FROM t TABLESAMPLE system(10)",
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
          (Identifier "system")
          (LParen "(")
          (NumberLiteral
            (Number "10"))
          (RParen ")"))))))"#
  );
}
