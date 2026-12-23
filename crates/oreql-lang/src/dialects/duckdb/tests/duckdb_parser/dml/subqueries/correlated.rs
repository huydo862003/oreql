use super::*;

#[test]
fn duckdb__subquery__correlated__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT *, (SELECT count(*) FROM other WHERE other.t_id = t.id) AS cnt FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (StarExpression
        (Whitespace " ")
        (Star "*"))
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
                  (Identifier "count")
                  (LParen "(")
                  (StarExpression
                    (Star "*"))
                  (RParen ")"))))
            (FromClause
              (Whitespace " ")
              (KeywordFrom "FROM")
              (TableExpression
                (Whitespace " ")
                (Identifier "other")))
            (WhereClause
              (Whitespace " ")
              (KeywordWhere "WHERE")
              (BinaryExpression
                (DotExpression
                  (Whitespace " ")
                  (Identifier "other")
                  (Dot ".")
                  (Identifier "t_id"))
                (Operator
                  (Whitespace " ")
                  (Eq "="))
                (DotExpression
                  (Whitespace " ")
                  (Identifier "t")
                  (Dot ".")
                  (Identifier "id")))))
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
      (Identifier "t"))))"#
  );
}
