use super::*;

/// Oracle ORDER SIBLINGS BY in hierarchical query
#[test]
fn oracle__select__order_siblings_by__should_parse() {
  assert_tree!(
    OracleDialect,
    "SELECT id, name FROM emp START WITH manager_id IS NULL CONNECT BY PRIOR id = manager_id ORDER SIBLINGS BY name",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (ColumnReference
      (Whitespace " ")
      (Identifier "id"))
    (Comma ",")
    (ColumnReference
      (Whitespace " ")
      (Identifier "name")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (TableReference
        (Whitespace " ")
        (Identifier "emp"))))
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
      (Identifier "manager_id")))
  (OrderByClause
    (Whitespace " ")
    (KeywordOrderBy "ORDER SIBLINGS BY")
    (OrderedExpression
      (Whitespace " ")
      (Identifier "name"))))"#
  );
}
