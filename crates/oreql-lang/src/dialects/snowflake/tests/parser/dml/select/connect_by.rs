use super::*;

/// Snowflake CONNECT BY hierarchical query
#[test]
fn snowflake__select__connect_by__should_parse() {
  assert_tree!(
    SnowflakeDialect,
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

/// Snowflake START WITH CONNECT BY hierarchical query
#[test]
fn snowflake__select__start_with_connect_by__should_parse() {
  assert_tree!(
    SnowflakeDialect,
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

/// Snowflake CONNECT BY with reversed PRIOR: `START WITH cond CONNECT BY PRIOR col1 = col2`
#[test]
fn snowflake__select__start_with_connect_by_prior_reversed__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "SELECT emp_id FROM employees START WITH manager_id IS NULL CONNECT BY PRIOR emp_id = manager_id",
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
    (UnaryExpression
      (Operator
        (Whitespace " ")
        (KeywordPrior "PRIOR"))
      (BinaryExpression
        (Whitespace " ")
        (Identifier "emp_id")
        (Operator
          (Whitespace " ")
          (Eq "="))
        (Whitespace " ")
        (Identifier "manager_id")))))"#
  );
}

/// Snowflake CONNECT BY NOCYCLE
#[test]
fn snowflake__select__connect_by_nocycle__should_parse() {
  assert_tree!(
    SnowflakeDialect,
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

/// Snowflake LEVEL pseudocolumn in hierarchical query
/// LEVEL is a non-reserved keyword and parses as a plain identifier in the SELECT list
#[test]
fn snowflake__select__connect_by_level_pseudocolumn__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "SELECT LEVEL, emp_id FROM employees CONNECT BY emp_id = PRIOR manager_id",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "LEVEL")
      (Comma ",")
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

/// Snowflake SYS_CONNECT_BY_PATH function in hierarchical query
/// SYS_CONNECT_BY_PATH is a plain identifier called as a function
#[test]
fn snowflake__select__connect_by_sys_connect_by_path__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "SELECT SYS_CONNECT_BY_PATH(name, '/') FROM t CONNECT BY id = PRIOR parent_id",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (CallExpression
        (Whitespace " ")
        (Identifier "SYS_CONNECT_BY_PATH")
        (LParen "(")
        (Identifier "name")
        (Comma ",")
        (StringLiteral
          (Whitespace " ")
          (String "'/'"))
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t")))
  (ConnectByClause
    (Whitespace " ")
    (KeywordConnectBy "CONNECT BY")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "id")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (UnaryExpression
        (Operator
          (Whitespace " ")
          (KeywordPrior "PRIOR"))
        (Whitespace " ")
        (Identifier "parent_id")))))"#
  );
}

/// Snowflake CONNECT_BY_ROOT prefix operator in hierarchical query
#[test]
fn snowflake__select__connect_by_root__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "SELECT CONNECT_BY_ROOT name FROM t CONNECT BY id = PRIOR parent_id",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (UnaryExpression
        (Operator
          (Whitespace " ")
          (KeywordConnectByRoot "CONNECT_BY_ROOT"))
        (Whitespace " ")
        (Identifier "name"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t")))
  (ConnectByClause
    (Whitespace " ")
    (KeywordConnectBy "CONNECT BY")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "id")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (UnaryExpression
        (Operator
          (Whitespace " ")
          (KeywordPrior "PRIOR"))
        (Whitespace " ")
        (Identifier "parent_id")))))"#
  );
}

/// Snowflake CONNECT_BY_ISCYCLE pseudocolumn with NOCYCLE
/// CONNECT_BY_ISCYCLE is a plain identifier (not a keyword) in Snowflake
#[test]
fn snowflake__select__connect_by_iscycle__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "SELECT CONNECT_BY_ISCYCLE, emp_id FROM employees CONNECT BY NOCYCLE emp_id = PRIOR manager_id",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "CONNECT_BY_ISCYCLE")
      (Comma ",")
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
