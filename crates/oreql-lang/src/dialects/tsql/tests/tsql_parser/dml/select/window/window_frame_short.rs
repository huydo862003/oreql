use super::*;

#[test]
fn tsql__select__window_rows_preceding_short__should_parse() {
  assert_tree!(
    TsqlDialect,
    "SELECT SUM(val) OVER (ORDER BY id ROWS 2 PRECEDING) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (WindowCallExpression
        (CallExpression
          (Whitespace " ")
          (Identifier "SUM")
          (LParen "(")
          (Identifier "val")
          (RParen ")"))
        (Whitespace " ")
        (KeywordOver "OVER")
        (WindowSpecification
          (Whitespace " ")
          (LParen "(")
          (OrderByClause
            (KeywordOrderBy "ORDER BY")
            (OrderedExpression
              (Whitespace " ")
              (Identifier "id")))
          (WindowFrame
            (Whitespace " ")
            (KeywordRows "ROWS")
            (WindowFrameBound
              (NumberLiteral
                (Whitespace " ")
                (Number "2"))
              (Whitespace " ")
              (KeywordPreceding "PRECEDING")))
          (RParen ")")))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

#[test]
fn tsql__select__window_range_unbounded_preceding_short__should_parse() {
  assert_tree!(
    TsqlDialect,
    "SELECT SUM(val) OVER (ORDER BY id RANGE UNBOUNDED PRECEDING) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (WindowCallExpression
        (CallExpression
          (Whitespace " ")
          (Identifier "SUM")
          (LParen "(")
          (Identifier "val")
          (RParen ")"))
        (Whitespace " ")
        (KeywordOver "OVER")
        (WindowSpecification
          (Whitespace " ")
          (LParen "(")
          (OrderByClause
            (KeywordOrderBy "ORDER BY")
            (OrderedExpression
              (Whitespace " ")
              (Identifier "id")))
          (WindowFrame
            (Whitespace " ")
            (KeywordRange "RANGE")
            (WindowFrameBound
              (Whitespace " ")
              (KeywordUnbounded "UNBOUNDED")
              (Whitespace " ")
              (KeywordPreceding "PRECEDING")))
          (RParen ")")))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}
