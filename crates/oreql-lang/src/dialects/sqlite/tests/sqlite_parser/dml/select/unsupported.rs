use super::*;

/* TABLESAMPLE */

/// TABLESAMPLE is not supported in SQLite
#[test]
fn sqlite__select__tablesample__should_parse() {
  assert_tree!(
    SqliteDialect,
    "SELECT * FROM t TABLESAMPLE (10 PERCENT)",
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
      (TableSampleExpression
        (Whitespace " ")
        (Identifier "t")
        (TableSampleClause
          (Whitespace " ")
          (KeywordTableSample "TABLESAMPLE")
          (Whitespace " ")
          (LParen "(")
          (NumberLiteral
            (Number "10"))
          (Whitespace " ")
          (KeywordPercent "PERCENT")
          (RParen ")"))))))"#
  );
}

/* LATERAL */

/// LATERAL subquery is not supported in SQLite
#[test]
fn sqlite__select__lateral_subquery__should_parse() {
  assert_tree!(
    SqliteDialect,
    "SELECT * FROM LATERAL (SELECT 1) AS sub",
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
      (TableAliasExpression
        (LateralExpression
          (Whitespace " ")
          (KeywordLateral "LATERAL")
          (SubqueryExpression
            (Whitespace " ")
            (LParen "(")
            (SelectStatement
              (SelectClause
                (KeywordSelect "SELECT")
                (SelectExpressionList
                  (NumberLiteral
                    (Whitespace " ")
                    (Number "1")))))
            (RParen ")")))
        (Whitespace " ")
        (KeywordAs "AS")
        (Whitespace " ")
        (Identifier "sub")))))"#
  );
}

/* FOR UPDATE */

/// FOR UPDATE is not supported in SQLite
#[test]
fn sqlite__select__for_update__should_parse() {
  assert_tree!(
    SqliteDialect,
    "SELECT * FROM t FOR UPDATE",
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
      (Whitespace " ")
      (Identifier "t")))
  (ForUpdateClause
    (Whitespace " ")
    (KeywordFor "FOR")
    (Whitespace " ")
    (KeywordUpdate "UPDATE")))"#
  );
}

/* QUALIFY */

/// QUALIFY is not supported in SQLite
#[test]
fn sqlite__select__qualify_clause__should_parse() {
  assert_tree!(
    SqliteDialect,
    "SELECT a FROM t QUALIFY row_number() OVER () = 1",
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
      (WindowCallExpression
        (CallExpression
          (Whitespace " ")
          (Identifier "row_number")
          (LParen "(")
          (RParen ")"))
        (Whitespace " ")
        (KeywordOver "OVER")
        (WindowSpecification
          (Whitespace " ")
          (LParen "(")
          (RParen ")")))
      (Operator
        (Whitespace " ")
        (Eq "="))
      (NumberLiteral
        (Whitespace " ")
        (Number "1")))))"#
  );
}

/* GROUP BY ROLLUP */

/// GROUP BY ROLLUP is not supported in SQLite
#[test]
fn sqlite__select__group_by_rollup__should_parse() {
  assert_tree!(
    SqliteDialect,
    "SELECT a FROM t GROUP BY ROLLUP (a)",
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
  (GroupByClause
    (Whitespace " ")
    (KeywordGroupBy "GROUP BY")
    (Rollup
      (Whitespace " ")
      (KeywordRollup "ROLLUP")
      (Whitespace " ")
      (LParen "(")
      (Identifier "a")
      (RParen ")"))))"#
  );
}
