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
