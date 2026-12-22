use super::*;

/// Hive `TABLESAMPLE (100 ROWS)` tablesample rows: parses correctly
#[test]
fn hive__select__tablesample_rows__should_parse() {
  assert_tree!(
    HiveDialect,
    "SELECT * FROM t TABLESAMPLE (100 ROWS)",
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
            (Number "100"))
          (Whitespace " ")
          (KeywordRows "ROWS")
          (RParen ")"))))))"#
  );
}
