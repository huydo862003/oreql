use super::*;

/// string_agg(col, ',' ORDER BY col): aggregate with ORDER BY
#[test]
fn postgres__expr__string_agg_order_by__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SELECT string_agg(col, ',' ORDER BY col) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (CallExpression
        (Whitespace " ")
        (Identifier "string_agg")
        (LParen "(")
        (Identifier "col")
        (Comma ",")
        (StringLiteral
          (Whitespace " ")
          (String "','"))
        (OrderByClause
          (Whitespace " ")
          (KeywordOrderBy "ORDER BY")
          (OrderedExpression
            (Whitespace " ")
            (Identifier "col")))
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

/// mode() WITHIN GROUP (ORDER BY col): ordered-set aggregate
#[test]
fn postgres__expr__ordered_set_aggregate__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SELECT mode() WITHIN GROUP (ORDER BY col) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (WithinGroupExpression
        (CallExpression
          (Whitespace " ")
          (KeywordMode "mode")
          (LParen "(")
          (RParen ")"))
        (Whitespace " ")
        (KeywordWithinGroup "WITHIN GROUP")
        (Whitespace " ")
        (LParen "(")
        (OrderByClause
          (KeywordOrderBy "ORDER BY")
          (OrderedExpression
            (Whitespace " ")
            (Identifier "col")))
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}
