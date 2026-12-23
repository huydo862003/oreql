use super::*;

/// CREATE FUNCTION with RETURNS and BEGIN/END body
#[test]
fn mysql__create_function__basic__should_parse() {
  assert_tree!(
    MysqlDialect,
    "CREATE FUNCTION myfunc() RETURNS INT BEGIN RETURN 1; END",
    r#"(CreateFunctionStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordFunction "FUNCTION")
  (Whitespace " ")
  (Identifier "myfunc")
  (LParen "(")
  (RParen ")")
  (Whitespace " ")
  (KeywordReturns "RETURNS")
  (DataType
    (Whitespace " ")
    (KeywordInt "INT"))
  (Whitespace " ")
  (KeywordBegin "BEGIN")
  (Whitespace " ")
  (KeywordReturn "RETURN")
  (Whitespace " ")
  (Number "1")
  (Semicolon ";")
  (Whitespace " ")
  (KeywordEnd "END"))"#
  );
}

#[test]
fn mysql__create_function__deterministic__should_parse() {
  assert_tree!(
    MysqlDialect,
    "CREATE FUNCTION square(x INT) RETURNS INT DETERMINISTIC RETURN x * x",
    r#"(CreateFunctionStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordFunction "FUNCTION")
  (Whitespace " ")
  (Identifier "square")
  (LParen "(")
  (ColumnDefinition
    (Identifier "x")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (RParen ")")
  (Whitespace " ")
  (KeywordReturns "RETURNS")
  (DataType
    (Whitespace " ")
    (KeywordInt "INT"))
  (Whitespace " ")
  (KeywordDeterministic "DETERMINISTIC")
  (Whitespace " ")
  (KeywordReturn "RETURN")
  (BinaryExpression
    (Whitespace " ")
    (Identifier "x")
    (Operator
      (Whitespace " ")
      (Star "*"))
    (Whitespace " ")
    (Identifier "x")))"#
  );
}

#[test]
fn mysql__create_function__reads_sql_data__should_parse() {
  assert_tree!(
    MysqlDialect,
    "CREATE FUNCTION get_name(id INT) RETURNS VARCHAR(100) READS SQL DATA BEGIN RETURN (SELECT name FROM t WHERE t.id = id); END",
    r#"(CreateFunctionStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordFunction "FUNCTION")
  (Whitespace " ")
  (Identifier "get_name")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (RParen ")")
  (Whitespace " ")
  (KeywordReturns "RETURNS")
  (DataType
    (Whitespace " ")
    (KeywordVarchar "VARCHAR")
    (DataTypeParameter
      (LParen "(")
      (NumberLiteral
        (Number "100"))
      (RParen ")")))
  (Whitespace " ")
  (KeywordReadsSqlData "READS SQL DATA")
  (Whitespace " ")
  (KeywordBegin "BEGIN")
  (Whitespace " ")
  (KeywordReturn "RETURN")
  (Whitespace " ")
  (LParen "(")
  (KeywordSelect "SELECT")
  (Whitespace " ")
  (Identifier "name")
  (Whitespace " ")
  (KeywordFrom "FROM")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordWhere "WHERE")
  (Whitespace " ")
  (Identifier "t")
  (Dot ".")
  (Identifier "id")
  (Whitespace " ")
  (Eq "=")
  (Whitespace " ")
  (Identifier "id")
  (RParen ")")
  (Semicolon ";")
  (Whitespace " ")
  (KeywordEnd "END"))"#
  );
}

#[test]
fn mysql__create_function__no_sql__should_parse() {
  assert_tree!(
    MysqlDialect,
    "CREATE FUNCTION rand_val() RETURNS FLOAT NO SQL RETURN RAND()",
    r#"(CreateFunctionStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordFunction "FUNCTION")
  (Whitespace " ")
  (Identifier "rand_val")
  (LParen "(")
  (RParen ")")
  (Whitespace " ")
  (KeywordReturns "RETURNS")
  (DataType
    (Whitespace " ")
    (KeywordFloat "FLOAT"))
  (Whitespace " ")
  (KeywordNoSql "NO SQL")
  (Whitespace " ")
  (KeywordReturn "RETURN")
  (CallExpression
    (Whitespace " ")
    (Identifier "RAND")
    (LParen "(")
    (RParen ")")))"#
  );
}

#[test]
fn mysql__create_function__modifies_sql_data__should_parse() {
  assert_tree!(
    MysqlDialect,
    "CREATE FUNCTION insert_and_return(val INT) RETURNS INT MODIFIES SQL DATA BEGIN INSERT INTO t VALUES (val); RETURN val; END",
    r#"(CreateFunctionStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordFunction "FUNCTION")
  (Whitespace " ")
  (Identifier "insert_and_return")
  (LParen "(")
  (ColumnDefinition
    (Identifier "val")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (RParen ")")
  (Whitespace " ")
  (KeywordReturns "RETURNS")
  (DataType
    (Whitespace " ")
    (KeywordInt "INT"))
  (Whitespace " ")
  (KeywordModifiesSqlData "MODIFIES SQL DATA")
  (Whitespace " ")
  (KeywordBegin "BEGIN")
  (Whitespace " ")
  (KeywordInsert "INSERT")
  (Whitespace " ")
  (KeywordInto "INTO")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordValues "VALUES")
  (Whitespace " ")
  (LParen "(")
  (Identifier "val")
  (RParen ")")
  (Semicolon ";")
  (Whitespace " ")
  (KeywordReturn "RETURN")
  (Whitespace " ")
  (Identifier "val")
  (Semicolon ";")
  (Whitespace " ")
  (KeywordEnd "END"))"#
  );
}
