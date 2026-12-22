use super::*;

#[test]
fn mysql__select__values_row__should_parse() {
  assert_tree!(
    "VALUES ROW(1, 'a'), ROW(2, 'b')",
    r#"(SelectStatement
  (ValuesClause
    (KeywordValues "VALUES")
    (RowExpression
      (Whitespace " ")
      (KeywordRow "ROW")
      (LParen "(")
      (NumberLiteral
        (Number "1"))
      (Comma ",")
      (StringLiteral
        (Whitespace " ")
        (String "'a'"))
      (RParen ")"))
    (Comma ",")
    (RowExpression
      (Whitespace " ")
      (KeywordRow "ROW")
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
fn mysql__select__values_row_multi__should_parse() {
  assert_tree!(
    MysqlDialect,
    "VALUES ROW(1, 2), ROW(3, 4), ROW(5, 6)",
    r#"(SelectStatement
  (ValuesClause
    (KeywordValues "VALUES")
    (RowExpression
      (Whitespace " ")
      (KeywordRow "ROW")
      (LParen "(")
      (NumberLiteral
        (Number "1"))
      (Comma ",")
      (NumberLiteral
        (Whitespace " ")
        (Number "2"))
      (RParen ")"))
    (Comma ",")
    (RowExpression
      (Whitespace " ")
      (KeywordRow "ROW")
      (LParen "(")
      (NumberLiteral
        (Number "3"))
      (Comma ",")
      (NumberLiteral
        (Whitespace " ")
        (Number "4"))
      (RParen ")"))
    (Comma ",")
    (RowExpression
      (Whitespace " ")
      (KeywordRow "ROW")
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
fn mysql__select__values_row_string__should_parse() {
  assert_tree!(
    MysqlDialect,
    "VALUES ROW('a', 1), ROW('b', 2)",
    r#"(SelectStatement
  (ValuesClause
    (KeywordValues "VALUES")
    (RowExpression
      (Whitespace " ")
      (KeywordRow "ROW")
      (LParen "(")
      (StringLiteral
        (String "'a'"))
      (Comma ",")
      (NumberLiteral
        (Whitespace " ")
        (Number "1"))
      (RParen ")"))
    (Comma ",")
    (RowExpression
      (Whitespace " ")
      (KeywordRow "ROW")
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
