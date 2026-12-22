use super::*;

#[test]
fn postgres__select__values_query__should_parse() {
  assert_tree!(
    "VALUES (1, 'a'), (2, 'b')",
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
      (RParen ")"))))"#
  );
}

#[test]
fn postgres__select__values_query_multi__should_parse() {
  assert_tree!(
    PostgresDialect,
    "VALUES (1, 2), (3, 4), (5, 6)",
    r#"(SelectStatement
  (ValuesClause
    (KeywordValues "VALUES")
    (TupleExpression
      (Whitespace " ")
      (LParen "(")
      (NumberLiteral
        (Number "1"))
      (Comma ",")
      (NumberLiteral
        (Whitespace " ")
        (Number "2"))
      (RParen ")"))
    (Comma ",")
    (TupleExpression
      (Whitespace " ")
      (LParen "(")
      (NumberLiteral
        (Number "3"))
      (Comma ",")
      (NumberLiteral
        (Whitespace " ")
        (Number "4"))
      (RParen ")"))
    (Comma ",")
    (TupleExpression
      (Whitespace " ")
      (LParen "(")
      (NumberLiteral
        (Number "5"))
      (Comma ",")
      (NumberLiteral
        (Whitespace " ")
        (Number "6"))
      (RParen ")"))))"#
  );
}

#[test]
fn postgres__select__values_query_string__should_parse() {
  assert_tree!(
    PostgresDialect,
    "VALUES ('a', 1), ('b', 2)",
    r#"(SelectStatement
  (ValuesClause
    (KeywordValues "VALUES")
    (TupleExpression
      (Whitespace " ")
      (LParen "(")
      (StringLiteral
        (String "'a'"))
      (Comma ",")
      (NumberLiteral
        (Whitespace " ")
        (Number "1"))
      (RParen ")"))
    (Comma ",")
    (TupleExpression
      (Whitespace " ")
      (LParen "(")
      (StringLiteral
        (String "'b'"))
      (Comma ",")
      (NumberLiteral
        (Whitespace " ")
        (Number "2"))
      (RParen ")"))))"#
  );
}
