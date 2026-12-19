use super::*;

#[test]
fn mysql__create_procedure__in_out_begin_end__should_parse() {
  assert_tree!(
    MysqlDialect,
    "CREATE PROCEDURE p_sum(IN a INT, OUT b INT) BEGIN SET b = a * 2; END",
    r#"(CreateProcedureStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordProcedure "PROCEDURE")
  (FunctionReference
    (Whitespace " ")
    (Identifier "p_sum"))
  (LParen "(")
  (ColumnDefinition
    (KeywordIn "IN")
    (Whitespace " ")
    (Identifier "a")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (KeywordOut "OUT")
    (Whitespace " ")
    (Identifier "b")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (RParen ")")
  (Whitespace " ")
  (KeywordBegin "BEGIN")
  (SetStatement
    (Whitespace " ")
    (KeywordSet "SET")
    (Whitespace " ")
    (Identifier "b")
    (Whitespace " ")
    (Eq "=")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "a")
      (Operator
        (Whitespace " ")
        (Star "*"))
      (NumberLiteral
        (Whitespace " ")
        (Number "2"))))
  (Semicolon ";")
  (Whitespace " ")
  (KeywordEnd "END"))"#
  );
}

#[test]
fn mysql__create_procedure__delimiter_and_multiple_statements__should_parse() {
  assert_tree!(
    MysqlDialect,
    "DELIMITER //\nCREATE PROCEDURE p_multi(IN a INT, OUT b INT) BEGIN SELECT a; SET b = a * 2; END //",
    r#"(CreateProcedureStatement
  (DelimiterLine "DELIMITER //")
  (Newline "\n")
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordProcedure "PROCEDURE")
  (FunctionReference
    (Whitespace " ")
    (Identifier "p_multi"))
  (LParen "(")
  (ColumnDefinition
    (KeywordIn "IN")
    (Whitespace " ")
    (Identifier "a")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (KeywordOut "OUT")
    (Whitespace " ")
    (Identifier "b")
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
      (ColumnReference
        (Whitespace " ")
        (Identifier "a"))))
  (Semicolon ";")
  (SetStatement
    (Whitespace " ")
    (KeywordSet "SET")
    (Whitespace " ")
    (Identifier "b")
    (Whitespace " ")
    (Eq "=")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "a")
      (Operator
        (Whitespace " ")
        (Star "*"))
      (NumberLiteral
        (Whitespace " ")
        (Number "2"))))
  (Semicolon ";")
  (Whitespace " ")
  (KeywordEnd "END"))"#
  );
}
