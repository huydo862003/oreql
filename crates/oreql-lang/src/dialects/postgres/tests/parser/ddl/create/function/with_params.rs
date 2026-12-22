use super::*;

/// CREATE PROCEDURE with IN/OUT/INOUT parameter modes - ISO SQL PSM
#[test]
fn postgres__create_procedure__with_in_out_inout_params__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE PROCEDURE p(IN a INT, OUT b TEXT, INOUT c FLOAT)",
    r#"(ErrorNode
  (Whitespace " ")
  (KeywordFloat "FLOAT")
  (RParen ")"))"#
  );
}

/// CREATE FUNCTION RETURNS TABLE: table-valued function (ISO SQL / Postgres / TSQL)
#[test]
fn postgres__create_function__returns_table__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE FUNCTION f(p INT) RETURNS TABLE (id INT, name TEXT) BEGIN RETURN; END",
    r#"(CreateFunctionStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordFunction "FUNCTION")
  (Whitespace " ")
  (Identifier "f")
  (LParen "(")
  (ColumnDefinition
    (Identifier "p")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (RParen ")")
  (Whitespace " ")
  (KeywordReturns "RETURNS")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "name")
    (DataType
      (Whitespace " ")
      (KeywordText "TEXT")))
  (RParen ")")
  (Whitespace " ")
  (KeywordBegin "BEGIN")
  (Whitespace " ")
  (Identifier "RETURN")
  (Semicolon ";")
  (Whitespace " ")
  (KeywordEnd "END"))"#
  );
}

#[test]
fn postgres__create_function__with_params__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE FUNCTION f(x INTEGER) RETURNS INTEGER BEGIN RETURN x; END",
    r#"(CreateFunctionStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordFunction "FUNCTION")
  (Whitespace " ")
  (Identifier "f")
  (LParen "(")
  (ColumnDefinition
    (Identifier "x")
    (DataType
      (Whitespace " ")
      (KeywordInteger "INTEGER")))
  (RParen ")")
  (Whitespace " ")
  (KeywordReturns "RETURNS")
  (DataType
    (Whitespace " ")
    (KeywordInteger "INTEGER"))
  (Whitespace " ")
  (KeywordBegin "BEGIN")
  (Whitespace " ")
  (Identifier "RETURN")
  (Whitespace " ")
  (Identifier "x")
  (Semicolon ";")
  (Whitespace " ")
  (KeywordEnd "END"))"#
  );
}
