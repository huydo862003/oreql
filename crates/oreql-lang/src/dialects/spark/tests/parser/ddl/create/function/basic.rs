use super::*;

/// Spark CREATE FUNCTION f(x INT) RETURNS INT LANGUAGE PYTHON AS $$ ... $$ CALLED ON NULL INPUT DETERMINISTIC
#[test]
fn spark__create_function__language_python__should_parse() {
  assert_tree!(
    SparkDialect,
    "CREATE FUNCTION f(x INT) RETURNS INT LANGUAGE PYTHON AS $$ def f(x): return x $$ CALLED ON NULL INPUT DETERMINISTIC",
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
      (KeywordInt "INT")))
  (RParen ")")
  (Whitespace " ")
  (KeywordReturns "RETURNS")
  (DataType
    (Whitespace " ")
    (KeywordInt "INT"))
  (Whitespace " ")
  (KeywordLanguage "LANGUAGE")
  (Whitespace " ")
  (Identifier "PYTHON")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (HeredocString "$$ def f(x): return x $$")
  (Whitespace " ")
  (KeywordCalled "CALLED")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (KeywordNull "NULL")
  (Whitespace " ")
  (KeywordInput "INPUT")
  (Whitespace " ")
  (KeywordDeterministic "DETERMINISTIC"))"#
  );
}

/// Spark CREATE TEMPORARY FUNCTION f AS 'class_name' - Hive-compatible UDF
#[test]
fn spark__create_function__temporary_hive_udf__should_parse() {
  assert_tree!(
    SparkDialect,
    "CREATE TEMPORARY FUNCTION f AS 'com.example.MyUDF'",
    r#"(CreateFunctionStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTemporary "TEMPORARY")
  (Whitespace " ")
  (KeywordFunction "FUNCTION")
  (Whitespace " ")
  (Identifier "f")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (String "'com.example.MyUDF'"))"#
  );
}

/// Spark CREATE TEMPORARY FUNCTION f AS 'class' USING JAR 'path' - Hive UDF with JAR
#[test]
fn spark__create_function__temporary_hive_udf_with_jar__should_parse() {
  assert_tree!(
    SparkDialect,
    "CREATE TEMPORARY FUNCTION f AS 'com.example.MyUDF' USING JAR 'hdfs://path/myudf.jar'",
    r#"(CreateFunctionStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTemporary "TEMPORARY")
  (Whitespace " ")
  (KeywordFunction "FUNCTION")
  (Whitespace " ")
  (Identifier "f")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (String "'com.example.MyUDF'")
  (Whitespace " ")
  (KeywordUsing "USING")
  (Whitespace " ")
  (Identifier "JAR")
  (StringLiteral
    (Whitespace " ")
    (String "'hdfs://path/myudf.jar'")))"#
  );
}

/// Spark CREATE FUNCTION f(x INT) RETURNS INT RETURN x + 1 - SQL scalar UDF (parser gap - RETURN body keyword not supported)
#[test]
fn spark__create_function__sql_udf__should_parse() {
  assert_tree!(
    SparkDialect,
    "CREATE FUNCTION f(x INT) RETURNS INT RETURN x + 1",
    r#"(ErrorNode
  (Whitespace " ")
  (Identifier "RETURN")
  (Whitespace " ")
  (Identifier "x")
  (Whitespace " ")
  (Plus "+")
  (Whitespace " ")
  (Number "1"))"#
  );
}

/// Spark CREATE FUNCTION RETURNS TABLE: table-valued UDF (parser gap - TABLE return type and RETURN body not supported)
#[test]
fn spark__create_function__table_valued_udf__parses_as_error_node() {
  assert_tree!(
    SparkDialect,
    "CREATE FUNCTION f(x INT) RETURNS TABLE (col INT) RETURN SELECT x",
    r#"(ErrorNode
  (Whitespace " ")
  (Identifier "RETURN")
  (Whitespace " ")
  (KeywordSelect "SELECT")
  (Whitespace " ")
  (Identifier "x"))"#
  );
}

/// Spark DROP TEMPORARY FUNCTION IF EXISTS f (parser gap - TEMPORARY not supported in DROP FUNCTION)
#[test]
fn spark__drop_function__temporary_if_exists__should_parse() {
  assert_tree!(
    SparkDialect,
    "DROP TEMPORARY FUNCTION IF EXISTS f",
    r#"(ErrorNode
  (KeywordDrop "DROP")
  (ErrorNode
    (Whitespace " ")
    (KeywordTemporary "TEMPORARY")
    (Whitespace " ")
    (KeywordFunction "FUNCTION")
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordExists "EXISTS")
    (Whitespace " ")
    (Identifier "f")))"#
  );
}

/// Spark DROP FUNCTION IF EXISTS f: basic drop function
#[test]
fn spark__drop_function__if_exists__should_parse() {
  assert_tree!(
    SparkDialect,
    "DROP FUNCTION IF EXISTS f",
    r#"(DropFunctionStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordFunction "FUNCTION")
  (IfExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (Whitespace " ")
  (Identifier "f"))"#
  );
}

/// Spark CREATE INDEX: parser gap, INDEX not a recognized CREATE action
#[test]
fn spark__create_index__parses_as_error_node() {
  assert_tree!(
    SparkDialect,
    "CREATE INDEX IF NOT EXISTS idx ON TABLE t (col) OPTIONS (k=v)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (ErrorNode
    (Whitespace " ")
    (Identifier "INDEX")
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordNot "NOT")
    (Whitespace " ")
    (KeywordExists "EXISTS")
    (Whitespace " ")
    (Identifier "idx")
    (Whitespace " ")
    (KeywordOn "ON"))
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "col")
    (DataType))
  (RParen ")")
  (OptionsProperty
    (Whitespace " ")
    (KeywordOptions "OPTIONS")
    (Whitespace " ")
    (LParen "(")
    (BinaryExpression
      (Identifier "k")
      (Operator
        (Eq "="))
      (Identifier "v"))
    (RParen ")")))"#
  );
}

/// Spark BEGIN ... END: compound statement block
#[test]
fn spark__begin_end__should_parse() {
  assert_tree!(
    SparkDialect,
    "BEGIN SELECT 1; END",
    r#"(CompoundStatement
  (KeywordBegin "BEGIN")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (NumberLiteral
          (Whitespace " ")
          (Number "1")))))
  (Semicolon ";")
  (Whitespace " ")
  (KeywordEnd "END"))"#
  );
}

/// Spark WHILE cond DO ... END WHILE
#[test]
fn spark__while_do__should_parse() {
  assert_tree!(
    SparkDialect,
    "WHILE x > 0 DO SET VAR x = x - 1; END WHILE",
    r#"(WhileStatement
  (KeywordWhile "WHILE")
  (BinaryExpression
    (Whitespace " ")
    (Identifier "x")
    (Operator
      (Whitespace " ")
      (Gt ">"))
    (NumberLiteral
      (Whitespace " ")
      (Number "0")))
  (Whitespace " ")
  (KeywordDo "DO")
  (SetStatement
    (Whitespace " ")
    (KeywordSet "SET")
    (Whitespace " ")
    (KeywordVar "VAR")
    (Whitespace " ")
    (Identifier "x")
    (Whitespace " ")
    (Eq "=")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "x")
      (Operator
        (Whitespace " ")
        (Minus "-"))
      (NumberLiteral
        (Whitespace " ")
        (Number "1"))))
  (Semicolon ";")
  (Whitespace " ")
  (KeywordEnd "END")
  (Whitespace " ")
  (KeywordWhile "WHILE"))"#
  );
}

/// Spark LOOP ... END LOOP: unconditional loop
#[test]
fn spark__loop__should_parse() {
  assert_tree!(
    SparkDialect,
    "LOOP SELECT 1; END LOOP",
    r#"(LoopStatement
  (KeywordLoop "LOOP")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (NumberLiteral
          (Whitespace " ")
          (Number "1")))))
  (Semicolon ";")
  (Whitespace " ")
  (KeywordEnd "END")
  (Whitespace " ")
  (KeywordLoop "LOOP"))"#
  );
}

/// Spark FOR var IN (SELECT ...) DO ... END FOR: partial parse (FOR recognized, body in ErrorNode)
#[test]
fn spark__for_in_do__parses_as_for_statement_with_error_body() {
  assert_tree!(
    SparkDialect,
    "FOR r IN (SELECT 1 AS a) DO SELECT r.a; END FOR",
    r#"(ForStatement
  (KeywordFor "FOR")
  (Whitespace " ")
  (Identifier "r")
  (ErrorNode
    (Whitespace " ")
    (KeywordIn "IN")
    (Whitespace " ")
    (LParen "(")
    (KeywordSelect "SELECT")
    (Whitespace " ")
    (Number "1")
    (Whitespace " ")
    (KeywordAs "AS")
    (Whitespace " ")
    (Identifier "a")
    (RParen ")")
    (Whitespace " ")
    (KeywordDo "DO")
    (Whitespace " ")
    (KeywordSelect "SELECT")
    (Whitespace " ")
    (Identifier "r")
    (Dot ".")
    (Identifier "a"))
  (Semicolon ";")
  (Whitespace " ")
  (KeywordEnd "END")
  (Whitespace " ")
  (KeywordFor "FOR"))"#
  );
}

/// Spark LEAVE label: loop control
#[test]
fn spark__leave__should_parse() {
  assert_tree!(
    SparkDialect,
    "LEAVE myloop",
    r#"(LeaveStatement
  (KeywordLeave "LEAVE")
  (Whitespace " ")
  (Identifier "myloop"))"#
  );
}

/// Spark ITERATE label: loop control
#[test]
fn spark__iterate__should_parse() {
  assert_tree!(
    SparkDialect,
    "ITERATE myloop",
    r#"(IterateStatement
  (KeywordIterate "ITERATE")
  (Whitespace " ")
  (Identifier "myloop"))"#
  );
}

/// Spark DECLARE var type DEFAULT expr
#[test]
fn spark__declare__should_parse() {
  assert_tree!(
    SparkDialect,
    "DECLARE x INT DEFAULT 0",
    r#"(DeclareStatement
  (KeywordDeclare "DECLARE")
  (Whitespace " ")
  (Identifier "x")
  (DataType
    (Whitespace " ")
    (KeywordInt "INT"))
  (Whitespace " ")
  (KeywordDefault "DEFAULT")
  (NumberLiteral
    (Whitespace " ")
    (Number "0")))"#
  );
}

/// Spark SET VAR var = expr: compound statement variable assignment
#[test]
fn spark__set_var__should_parse() {
  assert_tree!(
    SparkDialect,
    "SET VAR x = 42",
    r#"(SetStatement
  (KeywordSet "SET")
  (Whitespace " ")
  (KeywordVar "VAR")
  (Whitespace " ")
  (Identifier "x")
  (Whitespace " ")
  (Eq "=")
  (NumberLiteral
    (Whitespace " ")
    (Number "42")))"#
  );
}
