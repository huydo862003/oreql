use super::*;

/// INSERT with function calls in VALUES
#[test]
fn sqlite__insert__functions_in_values__should_parse() {
  assert_tree!(
    SqliteDialect,
    "INSERT INTO t (a, b) VALUES (RANDOM(), ABS(-1))",
    r#"(InsertStatement
  (KeywordInsert "INSERT")
  (IntoClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (TableReference
      (Whitespace " ")
      (Identifier "t"))
    (Whitespace " ")
    (LParen "(")
    (ColumnReference
      (Identifier "a"))
    (Comma ",")
    (ColumnReference
      (Whitespace " ")
      (Identifier "b"))
    (RParen ")"))
  (ValuesClause
    (Whitespace " ")
    (KeywordValues "VALUES")
    (TupleExpression
      (Whitespace " ")
      (LParen "(")
      (CallExpression
        (Identifier "RANDOM")
        (LParen "(")
        (RParen ")"))
      (Comma ",")
      (CallExpression
        (Whitespace " ")
        (Identifier "ABS")
        (LParen "(")
        (UnaryExpression
          (Operator
            (Minus "-"))
          (NumberLiteral
            (Number "1")))
        (RParen ")"))
      (RParen ")"))))"#
  );
}
