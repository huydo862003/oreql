use super::*;

/// PERCENTILE: exact percentile aggregate
#[test]
fn hive__expr__percentile__should_parse() {
  assert_tree!(
    HiveDialect,
    "SELECT PERCENTILE(col, 0.5) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (CallExpression
        (Whitespace " ")
        (Identifier "PERCENTILE")
        (LParen "(")
        (Identifier "col")
        (Comma ",")
        (NumberLiteral
          (Whitespace " ")
          (Number "0.5"))
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

/// PERCENTILE_APPROX: approximate percentile aggregate
#[test]
fn hive__expr__percentile_approx__should_parse() {
  assert_tree!(
    HiveDialect,
    "SELECT PERCENTILE_APPROX(col, 0.5) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (CallExpression
        (Whitespace " ")
        (Identifier "PERCENTILE_APPROX")
        (LParen "(")
        (Identifier "col")
        (Comma ",")
        (NumberLiteral
          (Whitespace " ")
          (Number "0.5"))
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}
