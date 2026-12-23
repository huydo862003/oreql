use super::*;

#[test]
fn redshift__select__subqueries__correlated__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "SELECT a.id, (SELECT MAX(b.val) FROM b WHERE b.id = a.id) AS max_val FROM a",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (DotExpression
        (Whitespace " ")
        (Identifier "a")
        (Dot ".")
        (Identifier "id"))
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
                  (Identifier "MAX")
                  (LParen "(")
                  (DotExpression
                    (Identifier "b")
                    (Dot ".")
                    (Identifier "val"))
                  (RParen ")"))))
            (FromClause
              (Whitespace " ")
              (KeywordFrom "FROM")
              (TableExpression
                (Whitespace " ")
                (Identifier "b")))
            (WhereClause
              (Whitespace " ")
              (KeywordWhere "WHERE")
              (BinaryExpression
                (DotExpression
                  (Whitespace " ")
                  (Identifier "b")
                  (Dot ".")
                  (Identifier "id"))
                (Operator
                  (Whitespace " ")
                  (Eq "="))
                (DotExpression
                  (Whitespace " ")
                  (Identifier "a")
                  (Dot ".")
                  (Identifier "id")))))
          (RParen ")"))
        (Whitespace " ")
        (KeywordAs "AS")
        (Whitespace " ")
        (Identifier "max_val"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "a"))))"#
  );
}
