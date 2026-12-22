use super::*;

/// T-SQL procedure parameter with cursor type
#[test]
fn tsql__create_procedure__cursor_param__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE PROCEDURE p (@c CURSOR) AS BEGIN END",
    r#"(CreateProcedureStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordProcedure "PROCEDURE")
  (Whitespace " ")
  (Identifier "p")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Parameter "@c")
    (DataType
      (Whitespace " ")
      (KeywordCursor "CURSOR")))
  (RParen ")")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (KeywordBegin "BEGIN")
  (Whitespace " ")
  (KeywordEnd "END"))"#
  );
}

/// T-SQL `CREATE PROCEDURE p AS EXTERNAL NAME assembly.class.method` (CLR procedure)
#[test]
fn tsql__create_procedure__clr__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE PROCEDURE p AS EXTERNAL NAME MyAssembly.[My.Class].Method",
    r#"(CreateProcedureStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordProcedure "PROCEDURE")
  (Whitespace " ")
  (Identifier "p")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (KeywordExternal "EXTERNAL")
  (Whitespace " ")
  (Identifier "NAME")
  (Whitespace " ")
  (Identifier "MyAssembly")
  (Dot ".")
  (Identifier "[My.Class]")
  (Dot ".")
  (Identifier "Method"))"#
  );
}

/// T-SQL `CREATE PROCEDURE p WITH NATIVE_COMPILATION, SCHEMABINDING AS BEGIN ATOMIC WITH (...) END`
#[test]
fn tsql__create_procedure__native_compilation__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE PROCEDURE p WITH NATIVE_COMPILATION, SCHEMABINDING AS BEGIN ATOMIC WITH (TRANSACTION ISOLATION LEVEL = SNAPSHOT, LANGUAGE = N'us_english') END",
    r#"(CreateProcedureStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordProcedure "PROCEDURE")
  (Whitespace " ")
  (Identifier "p")
  (Whitespace " ")
  (KeywordWith "WITH")
  (Whitespace " ")
  (Identifier "NATIVE_COMPILATION")
  (Comma ",")
  (Whitespace " ")
  (Identifier "SCHEMABINDING")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (KeywordBegin "BEGIN")
  (Whitespace " ")
  (KeywordAtomic "ATOMIC")
  (Whitespace " ")
  (KeywordWith "WITH")
  (Whitespace " ")
  (LParen "(")
  (KeywordTransaction "TRANSACTION")
  (Whitespace " ")
  (Identifier "ISOLATION")
  (Whitespace " ")
  (KeywordLevel "LEVEL")
  (Whitespace " ")
  (Eq "=")
  (Whitespace " ")
  (Identifier "SNAPSHOT")
  (Comma ",")
  (Whitespace " ")
  (KeywordLanguage "LANGUAGE")
  (Whitespace " ")
  (Eq "=")
  (Whitespace " ")
  (NationalString "N'us_english'")
  (RParen ")")
  (Whitespace " ")
  (KeywordEnd "END"))"#
  );
}

/// T-SQL `CREATE PROCEDURE p FOR REPLICATION AS ...` (FOR REPLICATION, replication filter procs)
#[test]
fn tsql__create_procedure__for_replication__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE PROCEDURE p FOR REPLICATION AS SELECT 1",
    r#"(CreateProcedureStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordProcedure "PROCEDURE")
  (Whitespace " ")
  (Identifier "p")
  (Whitespace " ")
  (KeywordFor "FOR")
  (Whitespace " ")
  (KeywordReplication "REPLICATION")
  (Whitespace " ")
  (KeywordAs "AS")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (NumberLiteral
          (Whitespace " ")
          (Number "1"))))))"#
  );
}

/// T-SQL `CREATE PROCEDURE p AS WITH RESULT SETS ((col type, ...))` typed result set hint
#[test]
fn tsql__create_procedure__with_result_sets__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE PROCEDURE p AS WITH RESULT SETS ((col1 INT, col2 VARCHAR(100)))",
    r#"(CreateProcedureStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordProcedure "PROCEDURE")
  (Whitespace " ")
  (Identifier "p")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (KeywordWith "WITH")
  (Whitespace " ")
  (Identifier "RESULT")
  (Whitespace " ")
  (Identifier "SETS")
  (Whitespace " ")
  (LParen "(")
  (LParen "(")
  (Identifier "col1")
  (Whitespace " ")
  (KeywordInt "INT")
  (Comma ",")
  (Whitespace " ")
  (Identifier "col2")
  (Whitespace " ")
  (KeywordVarchar "VARCHAR")
  (LParen "(")
  (Number "100")
  (RParen ")")
  (RParen ")")
  (RParen ")"))"#
  );
}

/// T-SQL `CREATE PROCEDURE p;1 AS ...` numbered procedure (deprecated)
#[test]
fn tsql__create_procedure__numbered__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE PROCEDURE p;1 AS SELECT 1",
    r#"(CreateProcedureStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordProcedure "PROCEDURE")
  (Whitespace " ")
  (Identifier "p"))"#
  );
}

/// T-SQL `CREATE PROCEDURE p @c CURSOR VARYING READONLY AS ...` with VARYING READONLY param modifiers
#[test]
fn tsql__create_procedure__varying_param__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE PROCEDURE p @c CURSOR VARYING READONLY AS SELECT 1",
    r#"(CreateProcedureStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordProcedure "PROCEDURE")
  (Whitespace " ")
  (Identifier "p")
  (ColumnDefinition
    (Whitespace " ")
    (Parameter "@c")
    (DataType
      (Whitespace " ")
      (KeywordCursor "CURSOR"))
    (Whitespace " ")
    (KeywordVarying "VARYING")
    (Whitespace " ")
    (KeywordReadonly "READONLY"))
  (Whitespace " ")
  (KeywordAs "AS")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (NumberLiteral
          (Whitespace " ")
          (Number "1"))))))"#
  );
}

/// T-SQL CREATE PROCEDURE basic form
#[test]
fn tsql__create_procedure__basic__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE PROCEDURE p @x INT AS BEGIN SELECT @x END",
    r#"(CreateProcedureStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordProcedure "PROCEDURE")
  (Whitespace " ")
  (Identifier "p")
  (ColumnDefinition
    (Whitespace " ")
    (Parameter "@x")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (KeywordBegin "BEGIN")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (PositionalParameter
          (Whitespace " ")
          (Parameter "@x")))))
  (Whitespace " ")
  (KeywordEnd "END"))"#
  );
}

/// T-SQL CREATE PROCEDURE with RECOMPILE option
#[test]
fn tsql__create_procedure__with_recompile__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE PROCEDURE p (@x INT) WITH RECOMPILE AS SELECT @x",
    r#"(CreateProcedureStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordProcedure "PROCEDURE")
  (Whitespace " ")
  (Identifier "p")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Parameter "@x")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (RParen ")")
  (Whitespace " ")
  (KeywordWith "WITH")
  (Whitespace " ")
  (Identifier "RECOMPILE")
  (Whitespace " ")
  (KeywordAs "AS")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (PositionalParameter
          (Whitespace " ")
          (Parameter "@x"))))))"#
  );
}
