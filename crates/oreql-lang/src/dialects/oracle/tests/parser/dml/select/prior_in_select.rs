use super::*;

#[test]
fn oracle__select__prior_in_select_list__should_parse() {
  assert_tree!(
    OracleDialect,
    "SELECT id, PRIOR parent_id FROM tree START WITH parent_id IS NULL CONNECT BY NOCYCLE PRIOR id = parent_id",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "id")
      (Comma ",")
      (UnaryExpression
        (Operator
          (Whitespace " ")
          (KeywordPrior "PRIOR"))
        (Whitespace " ")
        (Identifier "parent_id"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "tree")))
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
      (Identifier "parent_id"))))"#
  );
}

#[test]
fn oracle__select__prior_in_condition__should_parse() {
  assert_tree!(
    OracleDialect,
    "SELECT * FROM t WHERE PRIOR id = parent_id",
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
  (WhereClause
    (Whitespace " ")
    (KeywordWhere "WHERE")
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
fn oracle__select__prior_in_connect_by__should_parse() {
  assert_tree!(
    OracleDialect,
    "SELECT PRIOR name, PRIOR id FROM t CONNECT BY PRIOR id = parent_id",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (UnaryExpression
        (Operator
          (Whitespace " ")
          (KeywordPrior "PRIOR"))
        (Whitespace " ")
        (Identifier "name"))
      (Comma ",")
      (UnaryExpression
        (Operator
          (Whitespace " ")
          (KeywordPrior "PRIOR"))
        (Whitespace " ")
        (Identifier "id"))))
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
    (KeywordPrior "PRIOR")
    (Whitespace " ")
    (Identifier "id")
    (Whitespace " ")
    (Eq "=")
    (Whitespace " ")
    (Identifier "parent_id")))"#
  );
}
