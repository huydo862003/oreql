use super::*;

/// BigQuery DELETE FROM with WHERE clause
#[test]
fn bigquery__delete__basic__should_parse() {
  assert_tree!(
    BigqueryDialect,
    "DELETE FROM t WHERE id = 1",
    r#"(DeleteStatement
  (KeywordDelete "DELETE")
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t")))
  (WhereClause
    (Whitespace " ")
    (KeywordWhere "WHERE")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "id")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (NumberLiteral
        (Whitespace " ")
        (Number "1")))))"#
  );
}

/// BigQuery DELETE t WHERE (FROM keyword optional)
#[test]
fn bigquery__delete__from_optional__should_parse() {
  assert_tree!(
    BigqueryDialect,
    "DELETE t WHERE id = 1",
    r#"(DeleteStatement
  (KeywordDelete "DELETE")
  (Whitespace " ")
  (Identifier "t")
  (WhereClause
    (Whitespace " ")
    (KeywordWhere "WHERE")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "id")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (NumberLiteral
        (Whitespace " ")
        (Number "1")))))"#
  );
}

/// BigQuery DELETE WHERE NOT EXISTS subquery
#[test]
fn bigquery__delete__not_exists_subquery__should_parse() {
  assert_tree!(
    BigqueryDialect,
    "DELETE t WHERE NOT EXISTS (SELECT 1 FROM s)",
    r#"(DeleteStatement
  (KeywordDelete "DELETE")
  (Whitespace " ")
  (Identifier "t")
  (WhereClause
    (Whitespace " ")
    (KeywordWhere "WHERE")
    (UnaryExpression
      (Operator
        (Whitespace " ")
        (KeywordNot "NOT"))
      (ExistsExpression
        (Whitespace " ")
        (KeywordExists "EXISTS")
        (SubqueryExpression
          (Whitespace " ")
          (LParen "(")
          (SelectStatement
            (SelectClause
              (KeywordSelect "SELECT")
              (SelectExpressionList
                (NumberLiteral
                  (Whitespace " ")
                  (Number "1"))))
            (FromClause
              (Whitespace " ")
              (KeywordFrom "FROM")
              (TableExpression
                (Whitespace " ")
                (Identifier "s"))))
          (RParen ")"))))))"#
  );
}
