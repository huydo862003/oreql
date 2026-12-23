use super::*;

/// INSERT SET form - MySQL style key=value insert
#[test]
fn base__insert__set_form__should_parse() {
  assert_tree!(
    "INSERT INTO t SET a = 1, b = 'x'",
    r#"(InsertStatement
  (KeywordInsert "INSERT")
  (IntoClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (Whitespace " ")
    (Identifier "t"))
  (SetClause
    (Whitespace " ")
    (KeywordSet "SET")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "a")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (NumberLiteral
        (Whitespace " ")
        (Number "1")))
    (Comma ",")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "b")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (StringLiteral
        (Whitespace " ")
        (String "'x'")))))"#
  );
}

/// INSERT with multiple value tuples
#[test]
fn base__insert__multi_values__should_parse() {
  assert_tree!(
    "INSERT INTO t VALUES (1, 'a'), (2, 'b'), (3, 'c')",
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

/// INSERT DEFAULT VALUES
#[test]
fn base__insert__default_values__should_parse() {
  assert_tree!(
    "INSERT INTO t DEFAULT VALUES",
    r#"(InsertStatement
  (KeywordInsert "INSERT")
  (IntoClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (Whitespace " ")
    (Identifier "t"))
  (ValuesClause
    (Whitespace " ")
    (KeywordDefault "DEFAULT")
    (Whitespace " ")
    (KeywordValues "VALUES")))"#
  );
}

#[test]
fn base__insert__values_tree_snapshot__should_parse() {
  assert_tree!(
    "INSERT INTO users (id, name) VALUES (1, 'alice')",
    r#"(InsertStatement
  (KeywordInsert "INSERT")
  (IntoClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (Whitespace " ")
    (Identifier "users")
    (Whitespace " ")
    (LParen "(")
    (Identifier "id")
    (Comma ",")
    (Whitespace " ")
    (Identifier "name")
    (RParen ")"))
  (ValuesClause
    (Whitespace " ")
    (KeywordValues "VALUES")
    (TupleExpression
      (Whitespace " ")
      (LParen "(")
      (NumberLiteral
        (Number "1"))
      (Comma ",")
      (StringLiteral
        (Whitespace " ")
        (String "'alice'"))
      (RParen ")"))))"#
  );
}
