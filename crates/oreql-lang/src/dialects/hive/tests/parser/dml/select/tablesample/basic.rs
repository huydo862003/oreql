use super::*;

#[test]
fn hive__select__tablesample__should_parse() {
  assert_tree!(
    HiveDialect,
    "SELECT id FROM t TABLESAMPLE(1000 ROWS)",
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
            (Number "1000"))
          (Whitespace " ")
          (KeywordRows "ROWS")
          (RParen ")"))))))"#
  );
}
