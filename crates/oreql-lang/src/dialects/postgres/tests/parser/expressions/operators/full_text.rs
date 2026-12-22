use super::*;

/// to_tsvector(...) @@ to_tsquery(...): full-text search match operator
#[test]
fn postgres__expr__tsvector_match__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SELECT to_tsvector('english', col) @@ to_tsquery('word') FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (BinaryExpression
        (CallExpression
          (Whitespace " ")
          (Identifier "to_tsvector")
          (LParen "(")
          (StringLiteral
            (String "'english'"))
          (Comma ",")
          (Whitespace " ")
          (Identifier "col")
          (RParen ")"))
        (Operator
          (Whitespace " ")
          (DAt "@@"))
        (CallExpression
          (Whitespace " ")
          (Identifier "to_tsquery")
          (LParen "(")
          (StringLiteral
            (String "'word'"))
          (RParen ")")))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}
