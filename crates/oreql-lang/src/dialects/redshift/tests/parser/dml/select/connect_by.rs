use super::*;

/// Redshift CONNECT BY hierarchical query
#[test]
fn redshift__select__connect_by__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "SELECT emp_id, manager_id FROM employees CONNECT BY emp_id = PRIOR manager_id",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "emp_id")
      (Comma ",")
      (Whitespace " ")
      (Identifier "manager_id")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "employees")))
  (ConnectByClause
    (Whitespace " ")
    (KeywordConnectBy "CONNECT BY")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "emp_id")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (UnaryExpression
        (Operator
          (Whitespace " ")
          (KeywordPrior "PRIOR"))
        (Whitespace " ")
        (Identifier "manager_id")))))"#
  );
}

/// Redshift START WITH CONNECT BY hierarchical query
#[test]
fn redshift__select__start_with_connect_by__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "SELECT emp_id FROM employees START WITH manager_id IS NULL CONNECT BY emp_id = PRIOR manager_id",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "emp_id")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "employees")))
  (StartWithClause
    (Whitespace " ")
    (KeywordStartWith "START WITH")
    (IsExpression
      (Whitespace " ")
      (Identifier "manager_id")
      (Whitespace " ")
      (KeywordIs "IS")
      (NullLiteral
        (Whitespace " ")
        (KeywordNull "NULL"))))
  (ConnectByClause
    (Whitespace " ")
    (KeywordConnectBy "CONNECT BY")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "emp_id")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (UnaryExpression
        (Operator
          (Whitespace " ")
          (KeywordPrior "PRIOR"))
        (Whitespace " ")
        (Identifier "manager_id")))))"#
  );
}

/// Redshift CONNECT BY NOCYCLE
#[test]
fn redshift__select__connect_by_nocycle__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "SELECT emp_id FROM employees CONNECT BY NOCYCLE emp_id = PRIOR manager_id",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "emp_id")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "employees")))
  (ConnectByClause
    (Whitespace " ")
    (KeywordConnectBy "CONNECT BY")
    (Whitespace " ")
    (KeywordNocycle "NOCYCLE")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "emp_id")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (UnaryExpression
        (Operator
          (Whitespace " ")
          (KeywordPrior "PRIOR"))
        (Whitespace " ")
        (Identifier "manager_id")))))"#
  );
}
