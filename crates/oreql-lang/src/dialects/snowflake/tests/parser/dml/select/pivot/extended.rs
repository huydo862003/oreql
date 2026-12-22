use super::*;

/// Snowflake PIVOT with ANY ORDER BY: produces ErrorNode (not yet supported)
#[test]
fn snowflake__select__pivot__any_order_by__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "SELECT * FROM t PIVOT (SUM(v) FOR quarter IN (ANY ORDER BY quarter))",
    r#"(ErrorNode
  (RParen ")")
  (RParen ")"))"#
  );
}

/// Snowflake PIVOT with subquery IN clause
#[test]
fn snowflake__select__pivot__subquery_in__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "SELECT * FROM t PIVOT (SUM(v) FOR quarter IN (SELECT DISTINCT quarter FROM t))",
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
      (PivotExpression
        (Whitespace " ")
        (Identifier "t")
        (PivotClause
          (Whitespace " ")
          (KeywordPivot "PIVOT")
          (Whitespace " ")
          (LParen "(")
          (CallExpression
            (Identifier "SUM")
            (LParen "(")
            (Identifier "v")
            (RParen ")"))
          (Whitespace " ")
          (KeywordFor "FOR")
          (InExpression
            (Whitespace " ")
            (Identifier "quarter")
            (Whitespace " ")
            (KeywordIn "IN")
            (Whitespace " ")
            (LParen "(")
            (SubqueryExpression
              (SelectStatement
                (SelectClause
                  (KeywordSelect "SELECT")
                  (SetQuantifier
                    (Whitespace " ")
                    (KeywordDistinct "DISTINCT"))
                  (SelectExpressionList
                    (Whitespace " ")
                    (Identifier "quarter")))
                (FromClause
                  (Whitespace " ")
                  (KeywordFrom "FROM")
                  (TableExpression
                    (Whitespace " ")
                    (Identifier "t")))))
            (RParen ")"))
          (RParen ")"))))))"#
  );
}

/// Snowflake PIVOT with aggregate alias: `SUM(amount) AS total`
/// Note: aggregate alias syntax in PIVOT is not yet supported: produces ErrorNode
#[test]
fn snowflake__select__pivot__agg_alias__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "SELECT * FROM sales PIVOT (SUM(amount) AS total FOR quarter IN (Q1, Q2))",
    r#"(ErrorNode
  (RParen ")"))"#
  );
}

/// Snowflake PIVOT with per-value aliases in IN list: `'NY' AS new_york`
/// Note: aliases are parsed inline within the InExpression list
#[test]
fn snowflake__select__pivot__per_value_aliases__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "SELECT * FROM sales PIVOT (SUM(amount) FOR region IN ('NY' AS new_york, 'CA' AS california))",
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
      (PivotExpression
        (Whitespace " ")
        (Identifier "sales")
        (PivotClause
          (Whitespace " ")
          (KeywordPivot "PIVOT")
          (Whitespace " ")
          (LParen "(")
          (CallExpression
            (Identifier "SUM")
            (LParen "(")
            (Identifier "amount")
            (RParen ")"))
          (Whitespace " ")
          (KeywordFor "FOR")
          (InExpression
            (Whitespace " ")
            (Identifier "region")
            (Whitespace " ")
            (KeywordIn "IN")
            (Whitespace " ")
            (LParen "(")
            (StringLiteral
              (String "'NY'"))
            (Whitespace " ")
            (KeywordAs "AS")
            (Whitespace " ")
            (Identifier "new_york")
            (Comma ",")
            (StringLiteral
              (Whitespace " ")
              (String "'CA'"))
            (Whitespace " ")
            (KeywordAs "AS")
            (Whitespace " ")
            (Identifier "california")
            (RParen ")"))
          (RParen ")"))))))"#
  );
}

/// Snowflake PIVOT DEFAULT ON NULL: produces ErrorNode (not yet supported)
#[test]
fn snowflake__select__pivot__default_on_null__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "SELECT * FROM t PIVOT (SUM(v) FOR q IN (Q1, Q2)) DEFAULT ON NULL (0)",
    r#"(ErrorNode
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (KeywordNull "NULL")
  (Whitespace " ")
  (LParen "(")
  (Number "0")
  (RParen ")"))"#
  );
}
