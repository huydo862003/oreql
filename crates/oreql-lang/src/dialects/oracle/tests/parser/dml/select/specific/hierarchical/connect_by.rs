use super::*;

/// CONNECT BY hierarchical query
#[test]
fn oracle__select__connect_by__should_parse() {
  assert_tree!(
    OracleDialect,
    "SELECT id, name FROM t START WITH parent_id IS NULL CONNECT BY PRIOR id = parent_id",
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
      (Identifier "t")))
  (StartWithClause
    (Whitespace " ")
    (KeywordStartWith "START WITH")
    (IsExpression
      (Whitespace " ")
      (Identifier "parent_id")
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
      (Identifier "parent_id"))))"#
  );
}

#[test]
fn oracle__select__connect_by_prior__should_parse() {
  assert_tree!(
    OracleDialect,
    "SELECT * FROM t START WITH id = 1 CONNECT BY PRIOR id = parent_id",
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
      (Identifier "parent_id"))))"#
  );
}
