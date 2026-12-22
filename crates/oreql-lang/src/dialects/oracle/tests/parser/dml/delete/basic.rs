use super::*;

/// Oracle DELETE basic with WHERE clause
#[test]
fn oracle__delete__basic__should_parse() {
  assert_tree!(
    OracleDialect,
    "DELETE FROM employees WHERE department_id = 10",
    r#"(DeleteStatement
  (KeywordDelete "DELETE")
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "employees")))
  (WhereClause
    (Whitespace " ")
    (KeywordWhere "WHERE")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "department_id")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (NumberLiteral
        (Whitespace " ")
        (Number "10")))))"#
  );
}

/// Oracle DELETE FROM t RETURNING col INTO var
#[test]
fn oracle__delete__returning__should_parse() {
  assert_tree!(
    OracleDialect,
    "DELETE FROM t WHERE id = 1 RETURNING name INTO v_name",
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
        (Number "1"))))
  (ReturningClause
    (Whitespace " ")
    (KeywordReturning "RETURNING")
    (Whitespace " ")
    (Identifier "name"))
  (IntoClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (Whitespace " ")
    (Identifier "v_name")))"#
  );
}

/// Oracle DELETE with subquery in WHERE clause
#[test]
fn oracle__delete__subquery_where__should_parse() {
  assert_tree!(
    OracleDialect,
    "DELETE FROM employees WHERE department_id IN (SELECT department_id FROM departments WHERE location_id = 1700)",
    r#"(DeleteStatement
  (KeywordDelete "DELETE")
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "employees")))
  (WhereClause
    (Whitespace " ")
    (KeywordWhere "WHERE")
    (InExpression
      (Whitespace " ")
      (Identifier "department_id")
      (Whitespace " ")
      (KeywordIn "IN")
      (Whitespace " ")
      (LParen "(")
      (SubqueryExpression
        (SelectStatement
          (SelectClause
            (KeywordSelect "SELECT")
            (SelectExpressionList
              (Whitespace " ")
              (Identifier "department_id")))
          (FromClause
            (Whitespace " ")
            (KeywordFrom "FROM")
            (TableExpression
              (Whitespace " ")
              (Identifier "departments")))
          (WhereClause
            (Whitespace " ")
            (KeywordWhere "WHERE")
            (BinaryExpression
              (Whitespace " ")
              (Identifier "location_id")
              (Operator
                (Whitespace " ")
                (Eq "="))
              (NumberLiteral
                (Whitespace " ")
                (Number "1700"))))))
      (RParen ")"))))"#
  );
}
