use super::*;

#[test]
fn base__create_view__with_column_list__should_parse() {
  assert_tree!(
    "CREATE VIEW v (a, b) AS SELECT 1, 2",
    r#"(CreateViewStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordView "VIEW")
  (Whitespace " ")
  (Identifier "v")
  (Whitespace " ")
  (LParen "(")
  (Identifier "a")
  (Comma ",")
  (Whitespace " ")
  (Identifier "b")
  (RParen ")")
  (Whitespace " ")
  (KeywordAs "AS")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (NumberLiteral
          (Whitespace " ")
          (Number "1"))
        (Comma ",")
        (NumberLiteral
          (Whitespace " ")
          (Number "2"))))))"#
  );
}

#[test]
fn base__create_view__columns_three__should_parse() {
  assert_tree!(
    "CREATE VIEW summary (cat, total, avg) AS SELECT category, SUM(amount), AVG(amount) FROM sales GROUP BY category",
    r#"(CreateViewStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordView "VIEW")
  (Whitespace " ")
  (Identifier "summary")
  (Whitespace " ")
  (LParen "(")
  (Identifier "cat")
  (Comma ",")
  (Whitespace " ")
  (Identifier "total")
  (Comma ",")
  (Whitespace " ")
  (Identifier "avg")
  (RParen ")")
  (Whitespace " ")
  (KeywordAs "AS")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (Whitespace " ")
        (Identifier "category")
        (Comma ",")
        (CallExpression
          (Whitespace " ")
          (Identifier "SUM")
          (LParen "(")
          (Identifier "amount")
          (RParen ")"))
        (Comma ",")
        (CallExpression
          (Whitespace " ")
          (Identifier "AVG")
          (LParen "(")
          (Identifier "amount")
          (RParen ")"))))
    (FromClause
      (Whitespace " ")
      (KeywordFrom "FROM")
      (TableExpression
        (Whitespace " ")
        (Identifier "sales")))
    (GroupByClause
      (Whitespace " ")
      (KeywordGroupBy "GROUP BY")
      (Whitespace " ")
      (Identifier "category"))))"#
  );
}
