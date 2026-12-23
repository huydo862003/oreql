use super::*;

/// Window function with frame clause ROWS BETWEEN
#[test]
fn sqlite__select__window_function_rows_between__should_parse() {
  assert_tree!(
    SqliteDialect,
    "SELECT SUM(a) OVER (ORDER BY b ROWS BETWEEN 1 PRECEDING AND 1 FOLLOWING) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (WindowCallExpression
        (CallExpression
          (Whitespace " ")
          (Identifier "SUM")
          (LParen "(")
          (Identifier "a")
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
              (Identifier "b")))
          (WindowFrame
            (Whitespace " ")
            (KeywordRows "ROWS")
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

/// Window function with GROUPS frame type
#[test]
fn sqlite__select__window_groups_frame_type__should_parse() {
  assert_tree!(
    SqliteDialect,
    "SELECT ROW_NUMBER() OVER (ORDER BY a GROUPS UNBOUNDED PRECEDING) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (WindowCallExpression
        (CallExpression
          (Whitespace " ")
          (Identifier "ROW_NUMBER")
          (LParen "(")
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
              (Identifier "a")))
          (WindowFrame
            (Whitespace " ")
            (KeywordGroups "GROUPS")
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

#[test]
fn sqlite__select__window_frame_spec__should_parse() {
  assert_tree!(
    SqliteDialect,
    "SELECT a, sum(b) OVER (ROWS BETWEEN UNBOUNDED PRECEDING AND CURRENT ROW) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "a")
      (Comma ",")
      (WindowCallExpression
        (CallExpression
          (Whitespace " ")
          (Identifier "sum")
          (LParen "(")
          (Identifier "b")
          (RParen ")"))
        (Whitespace " ")
        (KeywordOver "OVER")
        (WindowSpecification
          (Whitespace " ")
          (LParen "(")
          (WindowFrame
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
