use super::*;

#[test]
fn tsql__select__values_table_constructor__should_parse() {
  assert_tree!(
    TsqlDialect,
    "SELECT * FROM (VALUES (1, 'a'), (2, 'b')) AS v(id, name)",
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
            (ValuesClause
              (KeywordValues "VALUES")
              (TupleExpression
                (Whitespace " ")
                (LParen "(")
                (NumberLiteral
                  (Number "1"))
                (Comma ",")
                (StringLiteral
                  (Whitespace " ")
                  (String "'a'"))
                (RParen ")"))
              (Comma ",")
              (TupleExpression
                (Whitespace " ")
                (LParen "(")
                (NumberLiteral
                  (Number "2"))
                (Comma ",")
                (StringLiteral
                  (Whitespace " ")
                  (String "'b'"))
                (RParen ")"))))
          (RParen ")"))
        (Whitespace " ")
        (KeywordAs "AS")
        (Whitespace " ")
        (Identifier "v")
        (LParen "(")
        (Identifier "id")
        (Comma ",")
        (Whitespace " ")
        (Identifier "name")
        (RParen ")")))))"#
  );
}
