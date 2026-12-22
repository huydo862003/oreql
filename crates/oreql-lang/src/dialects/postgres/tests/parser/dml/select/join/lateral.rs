use super::*;

#[test]
fn postgres__select__lateral_subquery__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SELECT * FROM t, LATERAL (SELECT * FROM orders o WHERE o.user_id = t.id) sub",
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
      (Identifier "t"))
    (Comma ",")
    (TableExpression
      (TableAliasExpression
        (LateralExpression
          (Whitespace " ")
          (KeywordLateral "LATERAL")
          (SubqueryExpression
            (Whitespace " ")
            (LParen "(")
            (SelectStatement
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
                    (Whitespace " ")
                    (Identifier "orders")
                    (Whitespace " ")
                    (Identifier "o"))))
              (WhereClause
                (Whitespace " ")
                (KeywordWhere "WHERE")
                (BinaryExpression
                  (DotExpression
                    (Whitespace " ")
                    (Identifier "o")
                    (Dot ".")
                    (Identifier "user_id"))
                  (Operator
                    (Whitespace " ")
                    (Eq "="))
                  (DotExpression
                    (Whitespace " ")
                    (Identifier "t")
                    (Dot ".")
                    (Identifier "id")))))
            (RParen ")")))
        (Whitespace " ")
        (Identifier "sub")))))"#
  );
}

#[test]
fn postgres__select__lateral_function__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SELECT t.id, f.val FROM t, LATERAL generate_series(1, t.n) AS f(val)",
    r#"(SelectStatement
  (SelectClause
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
        (Identifier "f")
        (Dot ".")
        (Identifier "val"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))
    (Comma ",")
    (TableExpression
      (TableAliasExpression
        (LateralExpression
          (Whitespace " ")
          (KeywordLateral "LATERAL")
          (CallExpression
            (Whitespace " ")
            (Identifier "generate_series")
            (LParen "(")
            (NumberLiteral
              (Number "1"))
            (Comma ",")
            (DotExpression
              (Whitespace " ")
              (Identifier "t")
              (Dot ".")
              (Identifier "n"))
            (RParen ")")))
        (Whitespace " ")
        (KeywordAs "AS")
        (Whitespace " ")
        (Identifier "f")
        (LParen "(")
        (Identifier "val")
        (RParen ")")))))"#
  );
}

#[test]
fn postgres__select__lateral_multiple__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SELECT t.id, f.val FROM t, LATERAL generate_series(1, 10) AS f(val)",
    r#"(SelectStatement
  (SelectClause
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
        (Identifier "f")
        (Dot ".")
        (Identifier "val"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))
    (Comma ",")
    (TableExpression
      (TableAliasExpression
        (LateralExpression
          (Whitespace " ")
          (KeywordLateral "LATERAL")
          (CallExpression
            (Whitespace " ")
            (Identifier "generate_series")
            (LParen "(")
            (NumberLiteral
              (Number "1"))
            (Comma ",")
            (NumberLiteral
              (Whitespace " ")
              (Number "10"))
            (RParen ")")))
        (Whitespace " ")
        (KeywordAs "AS")
        (Whitespace " ")
        (Identifier "f")
        (LParen "(")
        (Identifier "val")
        (RParen ")")))))"#
  );
}
