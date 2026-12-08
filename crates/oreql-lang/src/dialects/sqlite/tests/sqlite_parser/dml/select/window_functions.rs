use super::*;

/// SELECT with window function using OVER and PARTITION BY
#[test]
fn window_function_partition_by() {
  assert_tree!(
    SqliteDialect,
    "SELECT count(*) OVER (PARTITION BY a) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (WindowFunctionCall
      (FunctionCall
        (ColumnReference
          (Whitespace " ")
          (Identifier "count"))
        (LParen "(")
        (StarExpression
          (Star "*"))
        (RParen ")"))
      (Whitespace " ")
      (KeywordOver "OVER")
      (WindowSpecification
        (Whitespace " ")
        (LParen "(")
        (PartitionByClause
          (KeywordPartitionBy "PARTITION BY")
          (ColumnReference
            (Whitespace " ")
            (Identifier "a")))
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableReference
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

/// SELECT with window function using ORDER BY in window specification
#[test]
fn window_function_order_by() {
  assert_tree!(
    SqliteDialect,
    "SELECT a, row_number() OVER (ORDER BY a) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (ColumnReference
      (Whitespace " ")
      (Identifier "a"))
    (Comma ",")
    (WindowFunctionCall
      (FunctionCall
        (ColumnReference
          (Whitespace " ")
          (Identifier "row_number"))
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
            (ColumnReference
              (Whitespace " ")
              (Identifier "a"))))
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableReference
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

/// SELECT with window function using frame specification
/// SELECT with named window definition using WINDOW clause
#[test]
fn named_window() {
  assert_tree!(
    SqliteDialect,
    "SELECT count(*) OVER w FROM t WINDOW w AS (PARTITION BY a)",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (WindowFunctionCall
      (FunctionCall
        (ColumnReference
          (Whitespace " ")
          (Identifier "count"))
        (LParen "(")
        (StarExpression
          (Star "*"))
        (RParen ")"))
      (Whitespace " ")
      (KeywordOver "OVER")
      (Whitespace " ")
      (Identifier "w")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableReference
      (Whitespace " ")
      (Identifier "t")))
  (WindowClause
    (Whitespace " ")
    (KeywordWindow "WINDOW")
    (WindowDefinition
      (Whitespace " ")
      (Identifier "w")
      (Whitespace " ")
      (KeywordAs "AS")
      (WindowSpecification
        (Whitespace " ")
        (LParen "(")
        (PartitionByClause
          (KeywordPartitionBy "PARTITION BY")
          (ColumnReference
            (Whitespace " ")
            (Identifier "a")))
        (RParen ")")))))"#
  );
}

#[test]
fn window_function_frame_spec() {
  assert_tree!(
    SqliteDialect,
    "SELECT a, sum(b) OVER (ROWS BETWEEN UNBOUNDED PRECEDING AND CURRENT ROW) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (ColumnReference
      (Whitespace " ")
      (Identifier "a"))
    (Comma ",")
    (WindowFunctionCall
      (FunctionCall
        (ColumnReference
          (Whitespace " ")
          (Identifier "sum"))
        (LParen "(")
        (ColumnReference
          (Identifier "b"))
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
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableReference
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}
