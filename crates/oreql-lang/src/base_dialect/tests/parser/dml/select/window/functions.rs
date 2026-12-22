use super::*;

/// Window function with OVER clause containing PARTITION BY and ORDER BY
#[test]
fn base__select__window_function__should_parse() {
  assert_tree!(
    "SELECT ROW_NUMBER() OVER (PARTITION BY a ORDER BY b) FROM t",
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
          (PartitionByClause
            (KeywordPartitionBy "PARTITION BY")
            (Whitespace " ")
            (Identifier "a"))
          (OrderByClause
            (Whitespace " ")
            (KeywordOrderBy "ORDER BY")
            (OrderedExpression
              (Whitespace " ")
              (Identifier "b")))
          (RParen ")")))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

/// WINDOW clause with multiple window definitions
#[test]
fn base__select__window_multiple_definitions__should_parse() {
  assert_tree!(
    "SELECT a FROM t WINDOW w AS (a), w2 AS (b)",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "a")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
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
        (Identifier "a")
        (RParen ")")))
    (Comma ",")
    (WindowDefinition
      (Whitespace " ")
      (Identifier "w2")
      (Whitespace " ")
      (KeywordAs "AS")
      (WindowSpecification
        (Whitespace " ")
        (LParen "(")
        (Identifier "b")
        (RParen ")")))))"#
  );
}

/// Named WINDOW clause used as reference in OVER
#[test]
fn base__select__window_named_clause__should_parse() {
  assert_tree!(
    "SELECT ROW_NUMBER() OVER w FROM t WINDOW w AS (PARTITION BY a ORDER BY b)",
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
        (Whitespace " ")
        (Identifier "w"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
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
          (Whitespace " ")
          (Identifier "a"))
        (OrderByClause
          (Whitespace " ")
          (KeywordOrderBy "ORDER BY")
          (OrderedExpression
            (Whitespace " ")
            (Identifier "b")))
        (RParen ")")))))"#
  );
}

/// Window function with ROWS BETWEEN frame clause - ISO SQL F441 windowing functions
#[test]
fn base__select__window_frame_rows_between__should_parse() {
  assert_tree!(
    "SELECT SUM(val) OVER (ORDER BY ts ROWS BETWEEN UNBOUNDED PRECEDING AND CURRENT ROW) FROM t",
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
              (Identifier "ts")))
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

/// Window function with RANGE BETWEEN N PRECEDING AND N FOLLOWING - ISO SQL F441
#[test]
fn base__select__window_frame_range_between__should_parse() {
  assert_tree!(
    "SELECT AVG(val) OVER (ORDER BY ts RANGE BETWEEN 1 PRECEDING AND 1 FOLLOWING) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (WindowCallExpression
        (CallExpression
          (Whitespace " ")
          (Identifier "AVG")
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
              (Identifier "ts")))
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

/// QUALIFY clause filters window function results
#[test]
fn base__select__qualify_clause__should_parse() {
  assert_tree!(
    "SELECT a FROM t QUALIFY row_number() > 1",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "a")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t")))
  (QualifyClause
    (Whitespace " ")
    (KeywordQualify "QUALIFY")
    (BinaryExpression
      (CallExpression
        (Whitespace " ")
        (Identifier "row_number")
        (LParen "(")
        (RParen ")"))
      (Operator
        (Whitespace " ")
        (Gt ">"))
      (NumberLiteral
        (Whitespace " ")
        (Number "1")))))"#
  );
}
