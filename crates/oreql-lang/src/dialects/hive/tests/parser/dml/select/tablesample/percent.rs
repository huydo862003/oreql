use super::*;

#[test]
fn hive__select__tablesample__percent__should_parse() {
  assert_tree!(
    HiveDialect,
    "SELECT id FROM t TABLESAMPLE(10 PERCENT)",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "id")))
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
          (LParen "(")
          (NumberLiteral
            (Number "10"))
          (Whitespace " ")
          (KeywordPercent "PERCENT")
          (RParen ")"))))))"#
  );
}

/// Hive `TABLESAMPLE (10 PERCENT)` tablesample percent: parses correctly
#[test]
fn hive__select__tablesample_percent__should_parse() {
  assert_tree!(
    HiveDialect,
    "SELECT * FROM t TABLESAMPLE (10 PERCENT)",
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
          (NumberLiteral
            (Number "10"))
          (Whitespace " ")
          (KeywordPercent "PERCENT")
          (RParen ")"))))))"#
  );
}
