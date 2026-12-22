use super::*;

#[test]
fn duckdb__create_macro__scalar__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "CREATE MACRO add(a, b) AS a + b",
    r#"(CreateMacroStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordMacro "MACRO")
  (Whitespace " ")
  (KeywordAdd "add")
  (LParen "(")
  (Identifier "a")
  (Comma ",")
  (Whitespace " ")
  (Identifier "b")
  (RParen ")")
  (Whitespace " ")
  (KeywordAs "AS")
  (BinaryExpression
    (Whitespace " ")
    (Identifier "a")
    (Operator
      (Whitespace " ")
      (Plus "+"))
    (Whitespace " ")
    (Identifier "b")))"#
  );
}

#[test]
fn duckdb__create_macro__scalar_or_replace__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "CREATE OR REPLACE MACRO add(a, b) AS a + b",
    r#"(CreateMacroStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordOr "OR")
  (Whitespace " ")
  (KeywordReplace "REPLACE")
  (Whitespace " ")
  (KeywordMacro "MACRO")
  (Whitespace " ")
  (KeywordAdd "add")
  (LParen "(")
  (Identifier "a")
  (Comma ",")
  (Whitespace " ")
  (Identifier "b")
  (RParen ")")
  (Whitespace " ")
  (KeywordAs "AS")
  (BinaryExpression
    (Whitespace " ")
    (Identifier "a")
    (Operator
      (Whitespace " ")
      (Plus "+"))
    (Whitespace " ")
    (Identifier "b")))"#
  );
}

#[test]
fn duckdb__create_macro__table__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "CREATE MACRO t_macro(x) AS TABLE SELECT * FROM t WHERE id = x",
    r#"(CreateMacroStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordMacro "MACRO")
  (Whitespace " ")
  (Identifier "t_macro")
  (LParen "(")
  (Identifier "x")
  (RParen ")")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (StarExpression
          (Whitespace " ")
          (Star "*"))))
    (FromClause
      (Whitespace " ")
      (KeywordFrom "FROM")
      (TableExpression
        (Whitespace " ")
        (Identifier "t")))
    (WhereClause
      (Whitespace " ")
      (KeywordWhere "WHERE")
      (BinaryExpression
        (Whitespace " ")
        (Identifier "id")
        (Operator
          (Whitespace " ")
          (Eq "="))
        (Whitespace " ")
        (Identifier "x")))))"#
  );
}

#[test]
fn duckdb__create_macro__with_default_param__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "CREATE MACRO greet(name := 'World') AS 'Hello ' || name",
    r#"(CreateMacroStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordMacro "MACRO")
  (Whitespace " ")
  (Identifier "greet")
  (LParen "(")
  (Identifier "name")
  (Whitespace " ")
  (ColonEq ":=")
  (StringLiteral
    (Whitespace " ")
    (String "'World'"))
  (RParen ")")
  (Whitespace " ")
  (KeywordAs "AS")
  (BinaryExpression
    (StringLiteral
      (Whitespace " ")
      (String "'Hello '"))
    (Operator
      (Whitespace " ")
      (DPipe "||"))
    (Whitespace " ")
    (Identifier "name")))"#
  );
}
