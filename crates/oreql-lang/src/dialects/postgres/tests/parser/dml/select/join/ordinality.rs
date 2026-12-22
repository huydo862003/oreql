use super::*;

#[test]
fn postgres__select__with_ordinality__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SELECT * FROM generate_series(1, 5) WITH ORDINALITY AS s(n, ord)",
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
        (TableOrdinalityExpression
          (CallExpression
            (Whitespace " ")
            (Identifier "generate_series")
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
        (Identifier "n")
        (Comma ",")
        (Whitespace " ")
        (Identifier "ord")
        (RParen ")")))))"#
  );
}

#[test]
fn postgres__select__ordinality_with_alias__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SELECT * FROM unnest(ARRAY[1,2,3]) WITH ORDINALITY AS t(val, ord)",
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
        (TableOrdinalityExpression
          (UnnestExpression
            (Whitespace " ")
            (KeywordUnnest "unnest")
            (LParen "(")
            (ArrayExpression
              (KeywordArray "ARRAY")
              (LBracket "[")
              (NumberLiteral
                (Number "1"))
              (Comma ",")
              (NumberLiteral
                (Number "2"))
              (Comma ",")
              (NumberLiteral
                (Number "3"))
              (RBracket "]"))
            (RParen ")"))
          (Whitespace " ")
          (KeywordWith "WITH")
          (Whitespace " ")
          (KeywordOrdinality "ORDINALITY"))
        (Whitespace " ")
        (KeywordAs "AS")
        (Whitespace " ")
        (Identifier "t")
        (LParen "(")
        (Identifier "val")
        (Comma ",")
        (Whitespace " ")
        (Identifier "ord")
        (RParen ")")))))"#
  );
}
