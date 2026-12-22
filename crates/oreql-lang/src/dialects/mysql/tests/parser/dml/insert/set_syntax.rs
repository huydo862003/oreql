use super::*;

#[test]
fn mysql__insert__set_assignment__should_parse() {
  assert_tree!(
    MysqlDialect,
    "INSERT INTO t SET id = 1, name = 'a'",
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
      (Identifier "id")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (NumberLiteral
        (Whitespace " ")
        (Number "1")))
    (Comma ",")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "name")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (StringLiteral
        (Whitespace " ")
        (String "'a'")))))"#
  );
}

#[test]
fn mysql__insert__set_syntax_multi__should_parse() {
  assert_tree!(
    MysqlDialect,
    "INSERT INTO t SET a = 1, b = 'x', c = NULL",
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
        (String "'x'")))
    (Comma ",")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "c")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (NullLiteral
        (Whitespace " ")
        (KeywordNull "NULL")))))"#
  );
}

#[test]
fn mysql__insert__set_syntax_expr__should_parse() {
  assert_tree!(
    MysqlDialect,
    "INSERT INTO t SET a = a + 1, b = NOW()",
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
      (BinaryExpression
        (Whitespace " ")
        (Identifier "a")
        (Operator
          (Whitespace " ")
          (Plus "+"))
        (NumberLiteral
          (Whitespace " ")
          (Number "1"))))
    (Comma ",")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "b")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (CallExpression
        (Whitespace " ")
        (Identifier "NOW")
        (LParen "(")
        (RParen ")")))))"#
  );
}
