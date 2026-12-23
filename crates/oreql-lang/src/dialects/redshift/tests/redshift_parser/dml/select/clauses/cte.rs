use super::*;

#[test]
fn redshift__select__multiple_ctes__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "WITH a AS (SELECT 1), b AS (SELECT 2) SELECT * FROM a, b",
    r#"(SelectStatement
  (WithClause
    (KeywordWith "WITH")
    (CommonTableExpressionClause
      (Whitespace " ")
      (Identifier "a")
      (Whitespace " ")
      (KeywordAs "AS")
      (Whitespace " ")
      (LParen "(")
      (SelectStatement
        (SelectClause
          (KeywordSelect "SELECT")
          (SelectExpressionList
            (NumberLiteral
              (Whitespace " ")
              (Number "1")))))
      (RParen ")"))
    (Comma ",")
    (CommonTableExpressionClause
      (Whitespace " ")
      (Identifier "b")
      (Whitespace " ")
      (KeywordAs "AS")
      (Whitespace " ")
      (LParen "(")
      (SelectStatement
        (SelectClause
          (KeywordSelect "SELECT")
          (SelectExpressionList
            (NumberLiteral
              (Whitespace " ")
              (Number "2")))))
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
      (Identifier "a"))
    (Comma ",")
    (TableExpression
      (Whitespace " ")
      (Identifier "b"))))"#
  );
}
