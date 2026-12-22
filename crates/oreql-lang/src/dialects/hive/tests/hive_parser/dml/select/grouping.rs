use super::*;

#[test]
fn hive__select__grouping_sets__should_parse() {
  assert_tree!(
    HiveDialect,
    "SELECT region, dt, COUNT(*) FROM t GROUP BY GROUPING SETS ((region, dt), (region), ())",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "region")
      (Comma ",")
      (Whitespace " ")
      (Identifier "dt")
      (Comma ",")
      (CallExpression
        (Whitespace " ")
        (Identifier "COUNT")
        (LParen "(")
        (StarExpression
          (Star "*"))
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
        (Identifier "region")
        (Comma ",")
        (Whitespace " ")
        (Identifier "dt")
        (RParen ")"))
      (Comma ",")
      (ParenExpression
        (Whitespace " ")
        (LParen "(")
        (Identifier "region")
        (RParen ")"))
      (Comma ",")
      (ParenExpression
        (Whitespace " ")
        (LParen "(")
        (RParen ")"))
      (RParen ")"))))"#
  );
}

#[test]
fn hive__select__rollup__should_parse() {
  assert_tree!(
    HiveDialect,
    "SELECT region, dt, SUM(amt) FROM t GROUP BY ROLLUP(region, dt)",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "region")
      (Comma ",")
      (Whitespace " ")
      (Identifier "dt")
      (Comma ",")
      (CallExpression
        (Whitespace " ")
        (Identifier "SUM")
        (LParen "(")
        (Identifier "amt")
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
      (Identifier "region")
      (Comma ",")
      (Whitespace " ")
      (Identifier "dt")
      (RParen ")"))))"#
  );
}

#[test]
fn hive__select__cube__should_parse() {
  assert_tree!(
    HiveDialect,
    "SELECT region, dt, SUM(amt) FROM t GROUP BY CUBE(region, dt)",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "region")
      (Comma ",")
      (Whitespace " ")
      (Identifier "dt")
      (Comma ",")
      (CallExpression
        (Whitespace " ")
        (Identifier "SUM")
        (LParen "(")
        (Identifier "amt")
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
      (Identifier "region")
      (Comma ",")
      (Whitespace " ")
      (Identifier "dt")
      (RParen ")"))))"#
  );
}
