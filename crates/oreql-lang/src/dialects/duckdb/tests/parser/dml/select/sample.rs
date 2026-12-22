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

/// DuckDB SELECT FROM t TABLESAMPLE (n%): percentage sampling
#[test]
fn duckdb__select__tablesample__percent__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT * FROM t TABLESAMPLE (10%)",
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
          (LParen "(")
          (BinaryExpression
            (NumberLiteral
              (Number "10"))
            (Operator
              (Percent "%")))
          (RParen ")"))))))"#
  );
}

/// DuckDB USING SAMPLE percent-based sampling clause
#[test]
fn duckdb__select__using_sample__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "FROM t USING SAMPLE 10%",
    r#"(SelectStatement
  (FromClause
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t")))
  (TableSampleClause
    (Whitespace " ")
    (KeywordUsing "USING")
    (Whitespace " ")
    (KeywordSample "SAMPLE")
    (BinaryExpression
      (NumberLiteral
        (Whitespace " ")
        (Number "10"))
      (Operator
        (Percent "%")))))"#
  );
}
