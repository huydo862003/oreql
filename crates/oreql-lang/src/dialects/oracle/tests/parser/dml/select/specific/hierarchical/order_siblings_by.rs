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
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "id")
      (Comma ",")
      (Whitespace " ")
      (Identifier "name")))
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
    (KeywordOrderSiblingsBy "ORDER SIBLINGS BY")
    (OrderedExpression
      (Whitespace " ")
      (Identifier "name"))))"#
  );
}

#[test]
fn oracle__select__order_siblings_by_desc__should_parse() {
  assert_tree!(
    OracleDialect,
    "SELECT * FROM t START WITH id = 1 CONNECT BY PRIOR id = parent_id ORDER SIBLINGS BY name DESC",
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
      (Identifier "parent_id")))
  (OrderByClause
    (Whitespace " ")
    (KeywordOrderSiblingsBy "ORDER SIBLINGS BY")
    (OrderedExpression
      (Whitespace " ")
      (Identifier "name")
      (OrderByQualifier
        (Whitespace " ")
        (KeywordDesc "DESC")))))"#
  );
}

#[test]
fn oracle__select__order_siblings_by_multi__should_parse() {
  assert_tree!(
    OracleDialect,
    "SELECT * FROM t START WITH id = 1 CONNECT BY PRIOR id = parent_id ORDER SIBLINGS BY a, b",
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
      (Identifier "parent_id")))
  (OrderByClause
    (Whitespace " ")
    (KeywordOrderSiblingsBy "ORDER SIBLINGS BY")
    (OrderedExpression
      (Whitespace " ")
      (KeywordA "a"))
    (Comma ",")
    (OrderedExpression
      (Whitespace " ")
      (Identifier "b"))))"#
  );
}
