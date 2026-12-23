use super::*;

/// Named window reference with WINDOW clause
#[test]
fn sqlite__select__window_function_named_window__should_parse() {
  assert_tree!(
    SqliteDialect,
    "SELECT a, SUM(b) OVER w FROM t WINDOW w AS (ORDER BY a)",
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
          (Identifier "SUM")
          (LParen "(")
          (Identifier "b")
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
        (OrderByClause
          (KeywordOrderBy "ORDER BY")
          (OrderedExpression
            (Whitespace " ")
            (Identifier "a")))
        (RParen ")")))))"#
  );
}

/// SELECT with named window definition using WINDOW clause
#[test]
fn sqlite__select__named_window__should_parse() {
  assert_tree!(
    SqliteDialect,
    "SELECT count(*) OVER w FROM t WINDOW w AS (PARTITION BY a)",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (WindowCallExpression
        (CallExpression
          (Whitespace " ")
          (Identifier "count")
          (LParen "(")
          (StarExpression
            (Star "*"))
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
        (RParen ")")))))"#
  );
}

/// Window function with named window reference (bare identifier after OVER)
#[test]
fn sqlite__select__window_named_window_reference__should_parse() {
  assert_tree!(
    SqliteDialect,
    "SELECT ROW_NUMBER() OVER w FROM t WINDOW w AS (ORDER BY a)",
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
        (OrderByClause
          (KeywordOrderBy "ORDER BY")
          (OrderedExpression
            (Whitespace " ")
            (Identifier "a")))
        (RParen ")")))))"#
  );
}
