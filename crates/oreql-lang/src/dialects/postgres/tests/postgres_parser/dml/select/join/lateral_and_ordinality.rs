use super::*;

#[test]
fn postgres__select__lateral_subquery__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SELECT * FROM t, LATERAL (SELECT * FROM orders o WHERE o.user_id = t.id) sub",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (StarExpression
      (Whitespace " ")
      (Star "*")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (TableReference
        (Whitespace " ")
        (Identifier "t")))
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
                (StarExpression
                  (Whitespace " ")
                  (Star "*")))
              (FromClause
                (Whitespace " ")
                (KeywordFrom "FROM")
                (TableExpression
                  (TableAliasExpression
                    (TableReference
                      (Whitespace " ")
                      (Identifier "orders"))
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
fn postgres__select__with_ordinality__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SELECT * FROM generate_series(1, 5) WITH ORDINALITY AS s(n, ord)",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (StarExpression
      (Whitespace " ")
      (Star "*")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (TableAliasExpression
        (TableOrdinalityExpression
          (CallExpression
            (TableReference
              (Whitespace " ")
              (Identifier "generate_series"))
            (LParen "(")
            (NumberLiteral
              (Number "1"))
            (Comma ",")
            (NumberLiteral
              (Whitespace " ")
              (Number "5"))
            (RParen ")"))
          (Whitespace " ")
          (KeywordWith "WITH")
          (Whitespace " ")
          (KeywordOrdinality "ORDINALITY"))
        (Whitespace " ")
        (KeywordAs "AS")
        (Whitespace " ")
        (Identifier "s")
        (LParen "(")
        (ColumnReference
          (Identifier "n"))
        (Comma ",")
        (ColumnReference
          (Whitespace " ")
          (Identifier "ord"))
        (RParen ")")))))"#
  );
}
