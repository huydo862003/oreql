use super::*;

/// Snowflake UNPIVOT rotates columns back into rows
#[test]
fn snowflake__select__unpivot__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "SELECT * FROM sales UNPIVOT (amount FOR quarter IN (Q1, Q2))",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (StarExpression
        (Whitespace " ")
        (Star "*"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (UnpivotExpression
        (Whitespace " ")
        (Identifier "sales")
        (UnpivotClause
          (Whitespace " ")
          (KeywordUnpivot "UNPIVOT")
          (Whitespace " ")
          (LParen "(")
          (Identifier "amount")
          (Whitespace " ")
          (KeywordFor "FOR")
          (InExpression
            (Whitespace " ")
            (Identifier "quarter")
            (Whitespace " ")
            (KeywordIn "IN")
            (Whitespace " ")
            (LParen "(")
            (Identifier "Q1")
            (Comma ",")
            (Whitespace " ")
            (Identifier "Q2")
            (RParen ")"))
          (RParen ")"))))))"#
  );
}

/// Snowflake SELECT UNPIVOT INCLUDE NULLS
#[test]
fn snowflake__select__unpivot_include_nulls__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "SELECT * FROM t UNPIVOT INCLUDE NULLS (amount FOR quarter IN (Q1, Q2))",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (StarExpression
        (Whitespace " ")
        (Star "*"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (UnpivotExpression
        (Whitespace " ")
        (Identifier "t")
        (UnpivotClause
          (Whitespace " ")
          (KeywordUnpivot "UNPIVOT")
          (Whitespace " ")
          (KeywordInclude "INCLUDE")
          (Whitespace " ")
          (KeywordNulls "NULLS")
          (Whitespace " ")
          (LParen "(")
          (Identifier "amount")
          (Whitespace " ")
          (KeywordFor "FOR")
          (InExpression
            (Whitespace " ")
            (Identifier "quarter")
            (Whitespace " ")
            (KeywordIn "IN")
            (Whitespace " ")
            (LParen "(")
            (Identifier "Q1")
            (Comma ",")
            (Whitespace " ")
            (Identifier "Q2")
            (RParen ")"))
          (RParen ")"))))))"#
  );
}

/// Snowflake SELECT UNPIVOT EXCLUDE NULLS
#[test]
fn snowflake__select__unpivot_exclude_nulls__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "SELECT * FROM t UNPIVOT EXCLUDE NULLS (amount FOR quarter IN (Q1, Q2))",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (StarExpression
        (Whitespace " ")
        (Star "*"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (UnpivotExpression
        (Whitespace " ")
        (Identifier "t")
        (UnpivotClause
          (Whitespace " ")
          (KeywordUnpivot "UNPIVOT")
          (Whitespace " ")
          (KeywordExclude "EXCLUDE")
          (Whitespace " ")
          (KeywordNulls "NULLS")
          (Whitespace " ")
          (LParen "(")
          (Identifier "amount")
          (Whitespace " ")
          (KeywordFor "FOR")
          (InExpression
            (Whitespace " ")
            (Identifier "quarter")
            (Whitespace " ")
            (KeywordIn "IN")
            (Whitespace " ")
            (LParen "(")
            (Identifier "Q1")
            (Comma ",")
            (Whitespace " ")
            (Identifier "Q2")
            (RParen ")"))
          (RParen ")"))))))"#
  );
}

/// Snowflake UNPIVOT with multi-value column tuple (v1, v2) FOR col IN ((c1, c2), ...)
#[test]
fn snowflake__select__unpivot_multi_value__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "SELECT * FROM t UNPIVOT ((v1, v2) FOR col IN ((c1, c2), (c3, c4)))",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (StarExpression
        (Whitespace " ")
        (Star "*"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (UnpivotExpression
        (Whitespace " ")
        (Identifier "t")
        (UnpivotClause
          (Whitespace " ")
          (KeywordUnpivot "UNPIVOT")
          (Whitespace " ")
          (LParen "(")
          (TupleExpression
            (LParen "(")
            (Identifier "v1")
            (Comma ",")
            (Whitespace " ")
            (Identifier "v2")
            (RParen ")"))
          (Whitespace " ")
          (KeywordFor "FOR")
          (InExpression
            (Whitespace " ")
            (Identifier "col")
            (Whitespace " ")
            (KeywordIn "IN")
            (Whitespace " ")
            (LParen "(")
            (TupleExpression
              (LParen "(")
              (Identifier "c1")
              (Comma ",")
              (Whitespace " ")
              (Identifier "c2")
              (RParen ")"))
            (Comma ",")
            (TupleExpression
              (Whitespace " ")
              (LParen "(")
              (Identifier "c3")
              (Comma ",")
              (Whitespace " ")
              (Identifier "c4")
              (RParen ")"))
            (RParen ")"))
          (RParen ")"))))))"#
  );
}
