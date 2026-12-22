use super::*;

#[test]
fn duckdb__select__values__single_row__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "VALUES (1, 'a')",
    r#"(SelectStatement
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
      (RParen ")"))))"#
  );
}

#[test]
fn duckdb__select__values__three_rows__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "VALUES (1), (2), (3)",
    r#"(SelectStatement
  (ValuesClause
    (KeywordValues "VALUES")
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (NumberLiteral
        (Number "1"))
      (RParen ")"))
    (Comma ",")
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (NumberLiteral
        (Number "2"))
      (RParen ")"))
    (Comma ",")
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (NumberLiteral
        (Number "3"))
      (RParen ")"))))"#
  );
}

#[test]
fn duckdb__select__values__string_only__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "VALUES ('hello'), ('world')",
    r#"(SelectStatement
  (ValuesClause
    (KeywordValues "VALUES")
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (StringLiteral
        (String "'hello'"))
      (RParen ")"))
    (Comma ",")
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (StringLiteral
        (String "'world'"))
      (RParen ")"))))"#
  );
}

#[test]
fn duckdb__select__values__multi_row__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "VALUES (1, 'a'), (2, 'b'), (3, 'c')",
    r#"(SelectStatement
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
      (RParen ")"))
    (Comma ",")
    (TupleExpression
      (Whitespace " ")
      (LParen "(")
      (NumberLiteral
        (Number "3"))
      (Comma ",")
      (StringLiteral
        (Whitespace " ")
        (String "'c'"))
      (RParen ")"))))"#
  );
}
