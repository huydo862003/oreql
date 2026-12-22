use super::*;

/// FROM (SELECT ...) AS t: derived table
#[test]
fn base__subquery__derived_table__should_parse() {
  assert_tree!(
    "SELECT * FROM (SELECT 1 AS a) AS t",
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
      (TableAliasExpression
        (SubqueryExpression
          (Whitespace " ")
          (LParen "(")
          (SelectStatement
            (SelectClause
              (KeywordSelect "SELECT")
              (SelectExpressionList
                (AliasExpression
                  (NumberLiteral
                    (Whitespace " ")
                    (Number "1"))
                  (Whitespace " ")
                  (KeywordAs "AS")
                  (Whitespace " ")
                  (Identifier "a")))))
          (RParen ")"))
        (Whitespace " ")
        (KeywordAs "AS")
        (Whitespace " ")
        (Identifier "t")))))"#
  );
}

#[test]
fn base__subquery__derived_table_join__should_parse() {
  assert_tree!(
    "SELECT u.name, o.cnt FROM users u JOIN (SELECT user_id, COUNT(*) AS cnt FROM orders GROUP BY user_id) o ON u.id = o.user_id",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (DotExpression
        (Whitespace " ")
        (Identifier "u")
        (Dot ".")
        (Identifier "name"))
      (Comma ",")
      (DotExpression
        (Whitespace " ")
        (Identifier "o")
        (Dot ".")
        (Identifier "cnt"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (JoinExpression
      (TableExpression
        (TableAliasExpression
          (Whitespace " ")
          (Identifier "users")
          (Whitespace " ")
          (Identifier "u")))
      (Whitespace " ")
      (KeywordJoin "JOIN")
      (TableExpression
        (TableAliasExpression
          (SubqueryExpression
            (Whitespace " ")
            (LParen "(")
            (SelectStatement
              (SelectClause
                (KeywordSelect "SELECT")
                (SelectExpressionList
                  (Whitespace " ")
                  (Identifier "user_id")
                  (Comma ",")
                  (AliasExpression
                    (CallExpression
                      (Whitespace " ")
                      (Identifier "COUNT")
                      (LParen "(")
                      (StarExpression
                        (Star "*"))
                      (RParen ")"))
                    (Whitespace " ")
                    (KeywordAs "AS")
                    (Whitespace " ")
                    (Identifier "cnt"))))
              (FromClause
                (Whitespace " ")
                (KeywordFrom "FROM")
                (TableExpression
                  (Whitespace " ")
                  (Identifier "orders")))
              (GroupByClause
                (Whitespace " ")
                (KeywordGroupBy "GROUP BY")
                (Whitespace " ")
                (Identifier "user_id")))
            (RParen ")"))
          (Whitespace " ")
          (Identifier "o")))
      (JoinOnClause
        (Whitespace " ")
        (KeywordOn "ON")
        (BinaryExpression
          (DotExpression
            (Whitespace " ")
            (Identifier "u")
            (Dot ".")
            (Identifier "id"))
          (Operator
            (Whitespace " ")
            (Eq "="))
          (DotExpression
            (Whitespace " ")
            (Identifier "o")
            (Dot ".")
            (Identifier "user_id")))))))"#
  );
}
