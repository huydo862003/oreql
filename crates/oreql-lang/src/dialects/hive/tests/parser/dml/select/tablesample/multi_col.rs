use super::*;

#[test]
fn hive__select__tablesample__multi_col__should_parse() {
  assert_tree!(
    HiveDialect,
    "SELECT a, b FROM t TABLESAMPLE(1000 ROWS)",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "a")
      (Comma ",")
      (Whitespace " ")
      (Identifier "b")))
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
            (Number "1000"))
          (Whitespace " ")
          (KeywordRows "ROWS")
          (RParen ")"))))))"#
  );
}
