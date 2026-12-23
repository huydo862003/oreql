use super::*;

#[test]
fn duckdb__select__window__groups_between__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT sum(v) OVER (ORDER BY id GROUPS BETWEEN 1 PRECEDING AND 1 FOLLOWING) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (WindowCallExpression
        (CallExpression
          (Whitespace " ")
          (Identifier "sum")
          (LParen "(")
          (Identifier "v")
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
            (KeywordGroups "GROUPS")
            (Whitespace " ")
            (KeywordBetween "BETWEEN")
            (WindowFrameBound
              (NumberLiteral
                (Whitespace " ")
                (Number "1"))
              (Whitespace " ")
              (KeywordPreceding "PRECEDING"))
            (Whitespace " ")
            (KeywordAnd "AND")
            (WindowFrameBound
              (NumberLiteral
                (Whitespace " ")
                (Number "1"))
              (Whitespace " ")
              (KeywordFollowing "FOLLOWING")))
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
fn duckdb__select__window__rows_between__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT sum(v) OVER (ORDER BY id ROWS BETWEEN UNBOUNDED PRECEDING AND CURRENT ROW) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (WindowCallExpression
        (CallExpression
          (Whitespace " ")
          (Identifier "sum")
          (LParen "(")
          (Identifier "v")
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
            (Whitespace " ")
            (KeywordBetween "BETWEEN")
            (WindowFrameBound
              (Whitespace " ")
              (KeywordUnbounded "UNBOUNDED")
              (Whitespace " ")
              (KeywordPreceding "PRECEDING"))
            (Whitespace " ")
            (KeywordAnd "AND")
            (WindowFrameBound
              (Whitespace " ")
              (KeywordCurrentRow "CURRENT ROW")))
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
fn duckdb__select__window__exclude_current_row__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT sum(v) OVER (ORDER BY id ROWS BETWEEN UNBOUNDED PRECEDING AND CURRENT ROW EXCLUDE CURRENT ROW) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (WindowCallExpression
        (CallExpression
          (Whitespace " ")
          (Identifier "sum")
          (LParen "(")
          (Identifier "v")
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
            (Whitespace " ")
            (KeywordBetween "BETWEEN")
            (WindowFrameBound
              (Whitespace " ")
              (KeywordUnbounded "UNBOUNDED")
              (Whitespace " ")
              (KeywordPreceding "PRECEDING"))
            (Whitespace " ")
            (KeywordAnd "AND")
            (WindowFrameBound
              (Whitespace " ")
              (KeywordCurrentRow "CURRENT ROW"))
            (Whitespace " ")
            (KeywordExclude "EXCLUDE")
            (WindowExclude
              (Whitespace " ")
              (KeywordCurrentRow "CURRENT ROW")))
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
fn duckdb__select__window__range_between__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT sum(v) OVER (ORDER BY id RANGE BETWEEN 1 PRECEDING AND 1 FOLLOWING) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (WindowCallExpression
        (CallExpression
          (Whitespace " ")
          (Identifier "sum")
          (LParen "(")
          (Identifier "v")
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
            (Whitespace " ")
            (KeywordBetween "BETWEEN")
            (WindowFrameBound
              (NumberLiteral
                (Whitespace " ")
                (Number "1"))
              (Whitespace " ")
              (KeywordPreceding "PRECEDING"))
            (Whitespace " ")
            (KeywordAnd "AND")
            (WindowFrameBound
              (NumberLiteral
                (Whitespace " ")
                (Number "1"))
              (Whitespace " ")
              (KeywordFollowing "FOLLOWING")))
          (RParen ")")))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}
