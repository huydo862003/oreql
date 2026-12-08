use super::*;

/// Window function with OVER clause containing PARTITION BY and ORDER BY
#[test]
fn select_window_function() {
  assert_tree!(
    "SELECT ROW_NUMBER() OVER (PARTITION BY a ORDER BY b) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (WindowFunctionCall
      (FunctionCall
        (ColumnReference
          (Whitespace " ")
          (Identifier "ROW_NUMBER"))
        (LParen "(")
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
        (OrderByClause
          (Whitespace " ")
          (KeywordOrderBy "ORDER BY")
          (OrderedExpression
            (ColumnReference
              (Whitespace " ")
              (Identifier "b"))))
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableReference
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

/// WINDOW clause with multiple window definitions
#[test]
fn select_window_multiple_definitions() {
  assert_tree!(
    "SELECT a FROM t WINDOW w AS (a), w2 AS (b)",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (ColumnReference
      (Whitespace " ")
      (Identifier "a")))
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

/// QUALIFY clause filters window function results
#[test]
fn select_qualify_clause() {
  assert_tree!(
    "SELECT a FROM t QUALIFY row_number() > 1",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (ColumnReference
      (Whitespace " ")
      (Identifier "a")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableReference
      (Whitespace " ")
      (Identifier "t")))
  (QualifyClause
    (Whitespace " ")
    (KeywordQualify "QUALIFY")
    (BinaryExpression
      (FunctionCall
        (ColumnReference
          (Whitespace " ")
          (Identifier "row_number"))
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
