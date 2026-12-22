use super::*;

/// Spark SELECT ORDER BY col NULLS FIRST
#[test]
fn spark__select__nulls_first__should_parse() {
  assert_tree!(
    SparkDialect,
    "SELECT col FROM t ORDER BY col NULLS FIRST",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "col")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t")))
  (OrderByClause
    (Whitespace " ")
    (KeywordOrderBy "ORDER BY")
    (OrderedExpression
      (Whitespace " ")
      (Identifier "col")
      (OrderByQualifier
        (Whitespace " ")
        (KeywordNulls "NULLS")
        (Whitespace " ")
        (KeywordFirst "FIRST")))))"#
  );
}

/// Spark SELECT ... LATERAL VIEW OUTER EXPLODE(arr) AS elem
#[test]
fn spark__select__lateral_view_outer__should_parse() {
  assert_tree!(
    SparkDialect,
    "SELECT elem FROM t LATERAL VIEW OUTER EXPLODE(arr) tv AS elem",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "elem")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t")))
  (LateralViewClause
    (Whitespace " ")
    (KeywordLateralView "LATERAL VIEW")
    (Whitespace " ")
    (KeywordOuter "OUTER")
    (CallExpression
      (Whitespace " ")
      (Identifier "EXPLODE")
      (LParen "(")
      (Identifier "arr")
      (RParen ")"))
    (Whitespace " ")
    (Identifier "tv")
    (Whitespace " ")
    (KeywordAs "AS")
    (Whitespace " ")
    (Identifier "elem")))"#
  );
}

/// Spark per-aggregate FILTER (WHERE cond)
#[test]
fn spark__select__aggregate_filter__should_parse() {
  assert_tree!(
    SparkDialect,
    "SELECT COUNT(col) FILTER (WHERE col > 0) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (FilterExpression
        (CallExpression
          (Whitespace " ")
          (Identifier "COUNT")
          (LParen "(")
          (Identifier "col")
          (RParen ")"))
        (Whitespace " ")
        (KeywordFilter "FILTER")
        (Whitespace " ")
        (LParen "(")
        (KeywordWhere "WHERE")
        (BinaryExpression
          (Whitespace " ")
          (Identifier "col")
          (Operator
            (Whitespace " ")
            (Gt ">"))
          (NumberLiteral
            (Whitespace " ")
            (Number "0")))
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}
