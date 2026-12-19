use super::*;

/// DELETE with ORDER BY and LIMIT removes rows in a specific order
#[test]
fn sqlite__delete_statement__with_order_by_and_limit__should_parse() {
  assert_tree!(
    SqliteDialect,
    "DELETE FROM t ORDER BY a LIMIT 10",
    r#"(DeleteStatement
  (KeywordDelete "DELETE")
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (TableReference
        (Whitespace " ")
        (Identifier "t"))))
  (OrderByClause
    (Whitespace " ")
    (KeywordOrderBy "ORDER BY")
    (OrderedExpression
      (Whitespace " ")
      (Identifier "a")))
  (LimitClause
    (Whitespace " ")
    (KeywordLimit "LIMIT")
    (NumberLiteral
      (Whitespace " ")
      (Number "10"))))"#
  );
}
