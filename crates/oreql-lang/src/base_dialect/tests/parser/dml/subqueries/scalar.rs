use super::*;

/// Scalar subquery in SELECT list
#[test]
fn base__subquery__scalar_in_select__should_parse() {
  assert_tree!(
    "SELECT (SELECT 1) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (SubqueryExpression
        (Whitespace " ")
        (LParen "(")
        (SelectStatement
          (SelectClause
            (KeywordSelect "SELECT")
            (SelectExpressionList
              (NumberLiteral
                (Whitespace " ")
                (Number "1")))))
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

#[test]
fn base__subquery__scalar_other__should_parse() {
  assert_tree!(
    "SELECT id, (SELECT COUNT(*) FROM orders WHERE user_id = u.id) AS order_count FROM users u",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "id")
      (Comma ",")
      (AliasExpression
        (SubqueryExpression
          (Whitespace " ")
          (LParen "(")
          (SelectStatement
            (SelectClause
              (KeywordSelect "SELECT")
              (SelectExpressionList
                (CallExpression
                  (Whitespace " ")
                  (Identifier "COUNT")
                  (LParen "(")
                  (StarExpression
                    (Star "*"))
                  (RParen ")"))))
            (FromClause
              (Whitespace " ")
              (KeywordFrom "FROM")
              (TableExpression
                (Whitespace " ")
                (Identifier "orders")))
            (WhereClause
              (Whitespace " ")
              (KeywordWhere "WHERE")
              (BinaryExpression
                (Whitespace " ")
                (Identifier "user_id")
                (Operator
                  (Whitespace " ")
                  (Eq "="))
                (DotExpression
                  (Whitespace " ")
                  (Identifier "u")
                  (Dot ".")
                  (Identifier "id")))))
          (RParen ")"))
        (Whitespace " ")
        (KeywordAs "AS")
        (Whitespace " ")
        (Identifier "order_count"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (TableAliasExpression
        (Whitespace " ")
        (Identifier "users")
        (Whitespace " ")
        (Identifier "u")))))"#
  );
}

#[test]
fn base__subquery__scalar_in_where__should_parse() {
  assert_tree!(
    "SELECT * FROM t WHERE a = (SELECT MAX(a) FROM t)",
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
      (Whitespace " ")
      (Identifier "a")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (SubqueryExpression
        (Whitespace " ")
        (LParen "(")
        (SelectStatement
          (SelectClause
            (KeywordSelect "SELECT")
            (SelectExpressionList
              (CallExpression
                (Whitespace " ")
                (Identifier "MAX")
                (LParen "(")
                (Identifier "a")
                (RParen ")"))))
          (FromClause
            (Whitespace " ")
            (KeywordFrom "FROM")
            (TableExpression
              (Whitespace " ")
              (Identifier "t"))))
        (RParen ")")))))"#
  );
}
