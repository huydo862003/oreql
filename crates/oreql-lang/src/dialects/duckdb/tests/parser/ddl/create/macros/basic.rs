use super::*;

/// DuckDB CREATE MACRO defines a scalar macro (inline function) using AS expression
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

/// DuckDB CREATE OR REPLACE TEMP MACRO
#[test]
fn duckdb__create_macro__or_replace_temp__should_parse() {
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

/// DuckDB CREATE MACRO table macro (returns a table)
#[test]
fn duckdb__create_macro__table__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "CREATE MACRO top_n(t, n) AS TABLE (SELECT * FROM t LIMIT n)",
    r#"(CreateMacroStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordMacro "MACRO")
  (Whitespace " ")
  (Identifier "top_n")
  (LParen "(")
  (Identifier "t")
  (Comma ",")
  (Whitespace " ")
  (Identifier "n")
  (RParen ")")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (SubqueryExpression
    (Whitespace " ")
    (LParen "(")
    (SelectStatement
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
          (Whitespace " ")
          (Identifier "t")))
      (LimitClause
        (Whitespace " ")
        (KeywordLimit "LIMIT")
        (Whitespace " ")
        (Identifier "n")))
    (RParen ")")))"#
  );
}

/// DuckDB CREATE MACRO with default parameter
#[test]
fn duckdb__create_macro__default_param__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "CREATE MACRO greet(name := 'World') AS 'Hello, ' || name",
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
      (String "'Hello, '"))
    (Operator
      (Whitespace " ")
      (DPipe "||"))
    (Whitespace " ")
    (Identifier "name")))"#
  );
}

/// DuckDB DROP MACRO IF EXISTS
#[test]
fn duckdb__drop_macro__if_exists__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "DROP MACRO IF EXISTS greet",
    r#"(DropMacroStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordMacro "MACRO")
  (IfExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (Whitespace " ")
  (Identifier "greet"))"#
  );
}
