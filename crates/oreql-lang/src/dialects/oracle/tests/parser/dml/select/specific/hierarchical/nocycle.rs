use super::*;

/// Oracle CONNECT BY NOCYCLE with CONNECT_BY_ROOT
#[test]
fn oracle__select__connect_by_nocycle__should_parse() {
  assert_tree!(
    OracleDialect,
    "SELECT CONNECT_BY_ROOT name FROM emp START WITH manager_id IS NULL CONNECT BY NOCYCLE PRIOR id = manager_id",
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
      (Identifier "emp")))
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
    (Whitespace " ")
    (KeywordNocycle "NOCYCLE")
    (BinaryExpression
      (UnaryExpression
        (Operator
          (Whitespace " ")
          (KeywordPrior "PRIOR"))
        (Whitespace " ")
        (Identifier "id"))
      (Operator
        (Whitespace " ")
        (Eq "="))
      (Whitespace " ")
      (Identifier "manager_id"))))"#
  );
}

#[test]
fn oracle__select__nocycle_connect_by__should_parse() {
  assert_tree!(
    OracleDialect,
    "SELECT * FROM t CONNECT BY NOCYCLE PRIOR id = parent_id",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (StarExpression
        (Whitespace " ")
        (Star "*"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (TableAliasExpression
        (Whitespace " ")
        (Identifier "t")
        (Whitespace " ")
        (KeywordConnectBy "CONNECT BY"))))
  (ErrorNode
    (Whitespace " ")
    (KeywordNocycle "NOCYCLE")
    (Whitespace " ")
    (KeywordPrior "PRIOR")
    (Whitespace " ")
    (Identifier "id")
    (Whitespace " ")
    (Eq "=")
    (Whitespace " ")
    (Identifier "parent_id")))"#
  );
}

#[test]
fn oracle__select__nocycle_start_with__should_parse() {
  assert_tree!(
    OracleDialect,
    "SELECT * FROM t START WITH id = 1 CONNECT BY NOCYCLE id = parent_id",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (StarExpression
        (Whitespace " ")
        (Star "*"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t")))
  (StartWithClause
    (Whitespace " ")
    (KeywordStartWith "START WITH")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "id")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (NumberLiteral
        (Whitespace " ")
        (Number "1"))))
  (ConnectByClause
    (Whitespace " ")
    (KeywordConnectBy "CONNECT BY")
    (Whitespace " ")
    (KeywordNocycle "NOCYCLE")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "id")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (Whitespace " ")
      (Identifier "parent_id"))))"#
  );
}
