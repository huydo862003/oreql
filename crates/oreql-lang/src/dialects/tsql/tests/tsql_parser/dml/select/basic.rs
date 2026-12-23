use super::*;

#[test]
fn tsql__select__basic__should_parse() {
  assert_tree!(
    TsqlDialect,
    "SELECT id, name FROM t",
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
      (Identifier "t"))))"#
  );
}

#[test]
fn tsql__select__with_alias__should_parse() {
  assert_tree!(
    TsqlDialect,
    "SELECT id AS user_id, name AS user_name FROM users",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (AliasExpression
        (Whitespace " ")
        (Identifier "id")
        (Whitespace " ")
        (KeywordAs "AS")
        (Whitespace " ")
        (Identifier "user_id"))
      (Comma ",")
      (AliasExpression
        (Whitespace " ")
        (Identifier "name")
        (Whitespace " ")
        (KeywordAs "AS")
        (Whitespace " ")
        (Identifier "user_name"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "users"))))"#
  );
}

#[test]
fn tsql__select__distinct__should_parse() {
  assert_tree!(
    TsqlDialect,
    "SELECT DISTINCT col FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SetQuantifier
      (Whitespace " ")
      (KeywordDistinct "DISTINCT"))
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "col")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}
