use super::*;

/// Oracle ROLLUP grouping
#[test]
fn oracle__select__rollup__should_parse() {
  assert_tree!(
    OracleDialect,
    "SELECT a, SUM(b) FROM t GROUP BY ROLLUP(a, b)",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (KeywordA "a")
      (Comma ",")
      (CallExpression
        (Whitespace " ")
        (Identifier "SUM")
        (LParen "(")
        (Identifier "b")
        (RParen ")"))))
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
      (LParen "(")
      (KeywordA "a")
      (Comma ",")
      (Whitespace " ")
      (Identifier "b")
      (RParen ")"))))"#
  );
}

/// Oracle CUBE grouping
#[test]
fn oracle__select__cube__should_parse() {
  assert_tree!(
    OracleDialect,
    "SELECT a, SUM(b) FROM t GROUP BY CUBE(a, b)",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (KeywordA "a")
      (Comma ",")
      (CallExpression
        (Whitespace " ")
        (Identifier "SUM")
        (LParen "(")
        (Identifier "b")
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t")))
  (GroupByClause
    (Whitespace " ")
    (KeywordGroupBy "GROUP BY")
    (Cube
      (Whitespace " ")
      (KeywordCube "CUBE")
      (LParen "(")
      (KeywordA "a")
      (Comma ",")
      (Whitespace " ")
      (Identifier "b")
      (RParen ")"))))"#
  );
}

/// Oracle GROUPING SETS
#[test]
fn oracle__select__grouping_sets__should_parse() {
  assert_tree!(
    OracleDialect,
    "SELECT a, b, SUM(c) FROM t GROUP BY GROUPING SETS ((a, b), (a), ())",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (KeywordA "a")
      (Comma ",")
      (Whitespace " ")
      (Identifier "b")
      (Comma ",")
      (CallExpression
        (Whitespace " ")
        (Identifier "SUM")
        (LParen "(")
        (Identifier "c")
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t")))
  (GroupByClause
    (Whitespace " ")
    (KeywordGroupBy "GROUP BY")
    (GroupingSets
      (Whitespace " ")
      (KeywordGroupingSets "GROUPING SETS")
      (Whitespace " ")
      (LParen "(")
      (TupleExpression
        (LParen "(")
        (KeywordA "a")
        (Comma ",")
        (Whitespace " ")
        (Identifier "b")
        (RParen ")"))
      (Comma ",")
      (ParenExpression
        (Whitespace " ")
        (LParen "(")
        (KeywordA "a")
        (RParen ")"))
      (Comma ",")
      (ParenExpression
        (Whitespace " ")
        (LParen "(")
        (RParen ")"))
      (RParen ")"))))"#
  );
}

/// Oracle PIVOT basic
#[test]
fn oracle__select__pivot__should_parse() {
  assert_tree!(
    OracleDialect,
    "SELECT * FROM t PIVOT (SUM(amount) FOR quarter IN ('Q1' AS q1, 'Q2' AS q2))",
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
            (Identifier "amount")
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
            (StringLiteral
              (String "'Q1'"))
            (Whitespace " ")
            (KeywordAs "AS")
            (Whitespace " ")
            (Identifier "q1")
            (Comma ",")
            (StringLiteral
              (Whitespace " ")
              (String "'Q2'"))
            (Whitespace " ")
            (KeywordAs "AS")
            (Whitespace " ")
            (Identifier "q2")
            (RParen ")"))
          (RParen ")"))))))"#
  );
}

/// Oracle UNPIVOT
#[test]
fn oracle__select__unpivot__should_parse() {
  assert_tree!(
    OracleDialect,
    "SELECT * FROM t UNPIVOT (sales FOR quarter IN (q1, q2))",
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
          (Identifier "sales")
          (Whitespace " ")
          (KeywordFor "FOR")
          (InExpression
            (Whitespace " ")
            (Identifier "quarter")
            (Whitespace " ")
            (KeywordIn "IN")
            (Whitespace " ")
            (LParen "(")
            (Identifier "q1")
            (Comma ",")
            (Whitespace " ")
            (Identifier "q2")
            (RParen ")"))
          (RParen ")"))))))"#
  );
}

/// Oracle SELECT * FROM t SAMPLE(n) [SEED(m)]
#[test]
fn oracle__select__table_sample__should_parse() {
  assert_tree!(
    OracleDialect,
    "SELECT * FROM t SAMPLE(10)",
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
          (KeywordSample "SAMPLE")
          (LParen "(")
          (NumberLiteral
            (Number "10"))
          (RParen ")"))))))"#
  );
  assert_tree!(
    OracleDialect,
    "SELECT * FROM t SAMPLE(10) SEED(42)",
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
          (KeywordSample "SAMPLE")
          (LParen "(")
          (NumberLiteral
            (Number "10"))
          (RParen ")")
          (Whitespace " ")
          (KeywordSeed "SEED")
          (LParen "(")
          (NumberLiteral
            (Number "42"))
          (RParen ")"))))))"#
  );
}

/// Oracle DROP PROCEDURE [IF EXISTS] p
#[test]
fn oracle__drop_procedure__should_parse() {
  assert_tree!(
    OracleDialect,
    "DROP PROCEDURE p",
    r#"(DropProcedureStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordProcedure "PROCEDURE")
  (Whitespace " ")
  (Identifier "p"))"#
  );
}
