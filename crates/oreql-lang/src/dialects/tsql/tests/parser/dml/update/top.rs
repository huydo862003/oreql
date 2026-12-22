use super::*;

/// T-SQL UPDATE t WITH (NOLOCK) table hint
#[test]
fn tsql__update__with_nolock__should_parse() {
  assert_tree!(
    TsqlDialect,
    "UPDATE t WITH (NOLOCK) SET a = 1 WHERE id = 1",
    r#"(UpdateStatement
  (KeywordUpdate "UPDATE")
  (TableExpression
    (TableWithExpression
      (Whitespace " ")
      (Identifier "t")
      (WithProperty
        (Whitespace " ")
        (KeywordWith "WITH")
        (Whitespace " ")
        (LParen "(")
        (KeywordNolock "NOLOCK")
        (RParen ")"))))
  (SetClause
    (Whitespace " ")
    (KeywordSet "SET")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "a")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (NumberLiteral
        (Whitespace " ")
        (Number "1"))))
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

#[test]
fn tsql__update__top__should_parse() {
  assert_tree!(
    TsqlDialect,
    "UPDATE TOP (10) t SET a = 1",
    r#"(UpdateStatement
  (KeywordUpdate "UPDATE")
  (TopClause
    (Whitespace " ")
    (KeywordTop "TOP")
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (NumberLiteral
        (Number "10"))
      (RParen ")")))
  (TableExpression
    (Whitespace " ")
    (Identifier "t"))
  (SetClause
    (Whitespace " ")
    (KeywordSet "SET")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "a")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (NumberLiteral
        (Whitespace " ")
        (Number "1")))))"#
  );
}

#[test]
fn tsql__update__top__with_where__should_parse() {
  assert_tree!(
    TsqlDialect,
    "UPDATE TOP (10) t SET a = 1 WHERE id > 0",
    r#"(UpdateStatement
  (KeywordUpdate "UPDATE")
  (TopClause
    (Whitespace " ")
    (KeywordTop "TOP")
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (NumberLiteral
        (Number "10"))
      (RParen ")")))
  (TableExpression
    (Whitespace " ")
    (Identifier "t"))
  (SetClause
    (Whitespace " ")
    (KeywordSet "SET")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "a")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (NumberLiteral
        (Whitespace " ")
        (Number "1"))))
  (WhereClause
    (Whitespace " ")
    (KeywordWhere "WHERE")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "id")
      (Operator
        (Whitespace " ")
        (Gt ">"))
      (NumberLiteral
        (Whitespace " ")
        (Number "0")))))"#
  );
}
