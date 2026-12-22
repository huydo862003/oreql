use super::*;

/// MySQL CREATE PROCEDURE with IN parameter and BEGIN...END body
#[test]
fn mysql__create_procedure__in_param__should_parse() {
  assert_tree!(
    MysqlDialect,
    "CREATE PROCEDURE p(IN x INT) BEGIN SELECT x; END",
    r#"(CreateProcedureStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordProcedure "PROCEDURE")
  (Whitespace " ")
  (Identifier "p")
  (LParen "(")
  (ColumnDefinition
    (KeywordIn "IN")
    (Whitespace " ")
    (Identifier "x")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (RParen ")")
  (Whitespace " ")
  (KeywordBegin "BEGIN")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (Whitespace " ")
        (Identifier "x"))))
  (Semicolon ";")
  (Whitespace " ")
  (KeywordEnd "END"))"#
  );
}

/// MySQL CALL p(args)
#[test]
fn mysql__call__procedure_from_ddl_context__should_parse() {
  assert_tree!(
    MysqlDialect,
    "CALL p(1)",
    r#"(CallStatement
  (KeywordCall "CALL")
  (Whitespace " ")
  (Identifier "p")
  (LParen "(")
  (NumberLiteral
    (Number "1"))
  (RParen ")"))"#
  );
}
