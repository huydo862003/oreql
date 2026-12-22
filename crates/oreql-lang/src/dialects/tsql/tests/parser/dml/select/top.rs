use super::*;

/// T-SQL SELECT TOP n without parentheses: parser gap: `10 *` is treated as a multiply expression
#[test]
fn tsql__dml__top_no_parens__should_parse() {
  assert_tree!(
    TsqlDialect,
    "SELECT TOP 10 * FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (TopClause
      (Whitespace " ")
      (KeywordTop "TOP")
      (BinaryExpression
        (NumberLiteral
          (Whitespace " ")
          (Number "10"))
        (Operator
          (Whitespace " ")
          (Star "*"))))
    (SelectExpressionList))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

/// T-SQL SELECT TOP n PERCENT without parentheses
#[test]
fn tsql__dml__top_percent_no_parens__should_parse() {
  assert_tree!(
    TsqlDialect,
    "SELECT TOP 10 PERCENT * FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (TopClause
      (Whitespace " ")
      (KeywordTop "TOP")
      (NumberLiteral
        (Whitespace " ")
        (Number "10"))
      (Whitespace " ")
      (KeywordPercent "PERCENT"))
    (SelectExpressionList
      (StarExpression
        (Whitespace " ")
        (Star "*"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

/// T-SQL SELECT TOP n and TOP n PERCENT
#[test]
fn tsql__select__top__should_parse() {
  // TOP (n)
  assert_tree!(
    TsqlDialect,
    "SELECT TOP (10) col FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (TopClause
      (Whitespace " ")
      (KeywordTop "TOP")
      (ParenExpression
        (Whitespace " ")
        (LParen "(")
        (NumberLiteral
          (Number "10"))
        (RParen ")")))
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "col")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
  // TOP (n) PERCENT
  assert_tree!(
    TsqlDialect,
    "SELECT TOP (10) PERCENT col FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (TopClause
      (Whitespace " ")
      (KeywordTop "TOP")
      (ParenExpression
        (Whitespace " ")
        (LParen "(")
        (NumberLiteral
          (Number "10"))
        (RParen ")"))
      (Whitespace " ")
      (KeywordPercent "PERCENT"))
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "col")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

/// T-SQL SELECT TOP (n) WITH TIES
#[test]
fn tsql__select__top_with_ties_in_top_file__should_parse() {
  assert_tree!(
    TsqlDialect,
    "SELECT TOP (5) WITH TIES col FROM t ORDER BY col",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (TopClause
      (Whitespace " ")
      (KeywordTop "TOP")
      (ParenExpression
        (Whitespace " ")
        (LParen "(")
        (NumberLiteral
          (Number "5"))
        (RParen ")"))
      (Whitespace " ")
      (KeywordWith "WITH")
      (Whitespace " ")
      (KeywordTies "TIES"))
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
      (Identifier "col"))))"#
  );
}
