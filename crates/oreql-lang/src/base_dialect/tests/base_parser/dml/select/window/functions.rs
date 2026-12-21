use super::*;

/// Window function with OVER clause containing PARTITION BY and ORDER BY
#[test]
fn base__select_window_function() {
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
fn base__select_window_multiple_definitions() {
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

/// QUALIFY clause filters window function results
#[test]
fn base__select_qualify_clause() {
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
