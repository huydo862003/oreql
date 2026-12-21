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
