use super::*;

/// UNIQUE (subquery) predicate - ISO SQL F291 uniqueness test
#[test]
fn base__unique_predicate__simple__should_parse() {
  assert_expression!(
    "UNIQUE (SELECT id FROM t)",
    r#"(UniquePredicateExpression
  (KeywordUnique "UNIQUE")
  (Whitespace " ")
  (LParen "(")
  (SelectStatement
    (SelectClause
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (Whitespace " ")
        (Identifier "id")))
    (FromClause
      (Whitespace " ")
      (KeywordFrom "FROM")
      (TableExpression
        (Whitespace " ")
        (Identifier "t"))))
  (RParen ")"))"#
  );
}

/// UNIQUE predicate in WHERE clause context
#[test]
fn base__unique_predicate__in_where__should_parse() {
  assert_tree!(
    "SELECT 1 WHERE UNIQUE (SELECT a FROM t)",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (NumberLiteral
        (Whitespace " ")
        (Number "1"))))
  (WhereClause
    (Whitespace " ")
    (KeywordWhere "WHERE")
    (UniquePredicateExpression
      (Whitespace " ")
      (KeywordUnique "UNIQUE")
      (Whitespace " ")
      (LParen "(")
      (SelectStatement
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
            (Identifier "t"))))
      (RParen ")"))))"#
  );
}
