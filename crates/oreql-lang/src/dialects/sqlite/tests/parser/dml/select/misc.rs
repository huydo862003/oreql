use super::*;

/// SQLite CTE WITH name AS NOT MATERIALIZED hint
#[test]
fn sqlite__select__cte_not_materialized__should_parse() {
  assert_tree!(
    SqliteDialect,
    "WITH x AS NOT MATERIALIZED (SELECT 1) SELECT * FROM x",
    r#"(SelectStatement
  (WithClause
    (KeywordWith "WITH")
    (CommonTableExpressionClause
      (Whitespace " ")
      (Identifier "x")
      (Whitespace " ")
      (KeywordAs "AS")
      (MaterializedClause
        (Whitespace " ")
        (KeywordNot "NOT")
        (Whitespace " ")
        (KeywordMaterialized "MATERIALIZED"))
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
  (SelectClause
    (Whitespace " ")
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
      (Identifier "x"))))"#
  );
}

/// SQLite window frame EXCLUDE CURRENT ROW
#[test]
fn sqlite__select__window_frame_exclude__should_parse() {
  assert_tree!(
    SqliteDialect,
    "SELECT SUM(val) OVER (ORDER BY id ROWS BETWEEN UNBOUNDED PRECEDING AND CURRENT ROW EXCLUDE CURRENT ROW) FROM t",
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
              (Identifier "id")))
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
              (KeywordCurrentRow "CURRENT ROW"))
            (Whitespace " ")
            (KeywordExclude "EXCLUDE")
            (WindowExclude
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
