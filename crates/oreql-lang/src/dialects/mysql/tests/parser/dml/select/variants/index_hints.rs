use super::*;

#[test]
fn mysql__select__use_index_hint__should_parse() {
  assert_tree!(
    MysqlDialect,
    "SELECT * FROM users USE INDEX (idx_name) WHERE name = 'a'",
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
      (IndexHintExpression
        (Whitespace " ")
        (Identifier "users")
        (Whitespace " ")
        (KeywordUse "USE")
        (Whitespace " ")
        (KeywordIndex "INDEX")
        (Whitespace " ")
        (LParen "(")
        (Identifier "idx_name")
        (RParen ")"))))
  (WhereClause
    (Whitespace " ")
    (KeywordWhere "WHERE")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "name")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (StringLiteral
        (Whitespace " ")
        (String "'a'")))))"#
  );
}

#[test]
fn mysql__select__force_index__should_parse() {
  assert_tree!(
    MysqlDialect,
    "SELECT * FROM t FORCE INDEX (idx)",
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
      (IndexHintExpression
        (Whitespace " ")
        (Identifier "t")
        (Whitespace " ")
        (KeywordForce "FORCE")
        (Whitespace " ")
        (KeywordIndex "INDEX")
        (Whitespace " ")
        (LParen "(")
        (Identifier "idx")
        (RParen ")")))))"#
  );
}

/// MySQL SELECT IGNORE INDEX hint: prevent optimizer from using specified index
#[test]
fn mysql__select__ignore_index_hint__should_parse() {
  assert_tree!(
    MysqlDialect,
    "SELECT * FROM t IGNORE INDEX (idx1) WHERE id = 1",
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
      (IndexHintExpression
        (Whitespace " ")
        (Identifier "t")
        (Whitespace " ")
        (KeywordIgnore "IGNORE")
        (Whitespace " ")
        (KeywordIndex "INDEX")
        (Whitespace " ")
        (LParen "(")
        (Identifier "idx1")
        (RParen ")"))))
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
