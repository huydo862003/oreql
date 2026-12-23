use super::*;

#[test]
fn tsql__recursive_cte__anchor_and_recursive_member__should_parse() {
  assert_tree!(
    "WITH cte (id, parent_id) AS (SELECT id, parent_id FROM dbo.tree WHERE parent_id IS NULL UNION ALL SELECT t.id, t.parent_id FROM dbo.tree t INNER JOIN cte c ON t.parent_id = c.id) SELECT id FROM cte",
    r#"(SelectStatement
  (WithClause
    (KeywordWith "WITH")
    (CommonTableExpressionClause
      (Whitespace " ")
      (Identifier "cte")
      (Whitespace " ")
      (LParen "(")
      (Identifier "id")
      (Comma ",")
      (Whitespace " ")
      (Identifier "parent_id")
      (RParen ")")
      (Whitespace " ")
      (KeywordAs "AS")
      (Whitespace " ")
      (LParen "(")
      (UnionExpression
        (SelectStatement
          (SelectClause
            (KeywordSelect "SELECT")
            (SelectExpressionList
              (Whitespace " ")
              (Identifier "id")
              (Comma ",")
              (Whitespace " ")
              (Identifier "parent_id")))
          (FromClause
            (Whitespace " ")
            (KeywordFrom "FROM")
            (TableExpression
              (DotExpression
                (Whitespace " ")
                (Identifier "dbo")
                (Dot ".")
                (Identifier "tree"))))
          (WhereClause
            (Whitespace " ")
            (KeywordWhere "WHERE")
            (IsExpression
              (Whitespace " ")
              (Identifier "parent_id")
              (Whitespace " ")
              (KeywordIs "IS")
              (NullLiteral
                (Whitespace " ")
                (KeywordNull "NULL")))))
        (Whitespace " ")
        (KeywordUnion "UNION")
        (SetQuantifier
          (Whitespace " ")
          (KeywordAll "ALL"))
        (SelectStatement
          (SelectClause
            (Whitespace " ")
            (KeywordSelect "SELECT")
            (SelectExpressionList
              (DotExpression
                (Whitespace " ")
                (Identifier "t")
                (Dot ".")
                (Identifier "id"))
              (Comma ",")
              (DotExpression
                (Whitespace " ")
                (Identifier "t")
                (Dot ".")
                (Identifier "parent_id"))))
          (FromClause
            (Whitespace " ")
            (KeywordFrom "FROM")
            (JoinExpression
              (TableExpression
                (TableAliasExpression
                  (DotExpression
                    (Whitespace " ")
                    (Identifier "dbo")
                    (Dot ".")
                    (Identifier "tree"))
                  (Whitespace " ")
                  (Identifier "t")))
              (Whitespace " ")
              (KeywordInner "INNER")
              (Whitespace " ")
              (KeywordJoin "JOIN")
              (TableExpression
                (TableAliasExpression
                  (Whitespace " ")
                  (Identifier "cte")
                  (Whitespace " ")
                  (Identifier "c")))
              (JoinOnClause
                (Whitespace " ")
                (KeywordOn "ON")
                (BinaryExpression
                  (DotExpression
                    (Whitespace " ")
                    (Identifier "t")
                    (Dot ".")
                    (Identifier "parent_id"))
                  (Operator
                    (Whitespace " ")
                    (Eq "="))
                  (DotExpression
                    (Whitespace " ")
                    (Identifier "c")
                    (Dot ".")
                    (Identifier "id"))))))))
      (RParen ")")))
  (SelectClause
    (Whitespace " ")
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "id")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "cte"))))"#
  );
}

#[test]
fn tsql__select__recursive_cte__should_parse() {
  assert_tree!(
    TsqlDialect,
    "WITH t(n) AS (SELECT 1 UNION ALL SELECT n+1 FROM t WHERE n < 5) SELECT * FROM t",
    r#"(SelectStatement
  (WithClause
    (KeywordWith "WITH")
    (CommonTableExpressionClause
      (Whitespace " ")
      (Identifier "t")
      (LParen "(")
      (Identifier "n")
      (RParen ")")
      (Whitespace " ")
      (KeywordAs "AS")
      (Whitespace " ")
      (LParen "(")
      (UnionExpression
        (SelectStatement
          (SelectClause
            (KeywordSelect "SELECT")
            (SelectExpressionList
              (NumberLiteral
                (Whitespace " ")
                (Number "1")))))
        (Whitespace " ")
        (KeywordUnion "UNION")
        (SetQuantifier
          (Whitespace " ")
          (KeywordAll "ALL"))
        (SelectStatement
          (SelectClause
            (Whitespace " ")
            (KeywordSelect "SELECT")
            (SelectExpressionList
              (BinaryExpression
                (Whitespace " ")
                (Identifier "n")
                (Operator
                  (Plus "+"))
                (NumberLiteral
                  (Number "1")))))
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
              (Identifier "n")
              (Operator
                (Whitespace " ")
                (Lt "<"))
              (NumberLiteral
                (Whitespace " ")
                (Number "5"))))))
      (RParen ")")))
  (SelectClause
    (Whitespace " ")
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
      (Identifier "t"))))"#
  );
}
