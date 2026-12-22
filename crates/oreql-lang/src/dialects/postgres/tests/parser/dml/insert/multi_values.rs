use super::*;

/// INSERT with multiple value rows
#[test]
fn postgres__insert__multi_values__should_parse() {
  assert_tree!(
    PostgresDialect,
    "INSERT INTO t (a) VALUES (1), (2), (3)",
    r#"(InsertStatement
  (KeywordInsert "INSERT")
  (IntoClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (Whitespace " ")
    (Identifier "t")
    (Whitespace " ")
    (LParen "(")
    (Identifier "a")
    (RParen ")"))
  (ValuesClause
    (Whitespace " ")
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
fn postgres__insert__multi_values_three__should_parse() {
  assert_tree!(
    PostgresDialect,
    "INSERT INTO t VALUES (1, 2), (3, 4), (5, 6)",
    r#"(InsertStatement
  (KeywordInsert "INSERT")
  (IntoClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (Whitespace " ")
    (Identifier "t"))
  (ValuesClause
    (Whitespace " ")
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
fn postgres__insert__multi_values_schema__should_parse() {
  assert_tree!(
    PostgresDialect,
    "INSERT INTO myschema.t VALUES (1), (2)",
    r#"(InsertStatement
  (KeywordInsert "INSERT")
  (IntoClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (DotExpression
      (Whitespace " ")
      (Identifier "myschema")
      (Dot ".")
      (Identifier "t")))
  (ValuesClause
    (Whitespace " ")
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
      (RParen ")"))))"#
  );
}
