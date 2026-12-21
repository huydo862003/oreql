use super::*;

#[test]
fn mysql__create_procedure__delimiter_dollar_dollar__should_parse() {
  assert_tree!(
    MysqlDialect,
    "DELIMITER $$\nCREATE PROCEDURE p1() BEGIN SELECT 1; END $$",
    r#"(CreateProcedureStatement
  (DelimiterLine "DELIMITER $$")
  (Newline "\n")
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordProcedure "PROCEDURE")
  (Whitespace " ")
  (Identifier "p1")
  (LParen "(")
  (RParen ")")
  (Whitespace " ")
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

#[test]
fn mysql__create_procedure__delimiter_double_semicolon__should_parse() {
  assert_tree!(
    MysqlDialect,
    "DELIMITER ;;\nCREATE PROCEDURE p2() BEGIN SELECT 1; END ;;",
    r#"(CreateProcedureStatement
  (DelimiterLine "DELIMITER ;;")
  (Newline "\n")
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordProcedure "PROCEDURE")
  (Whitespace " ")
  (Identifier "p2")
  (LParen "(")
  (RParen ")")
  (Whitespace " ")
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

#[test]
fn mysql__create_procedure__delimiter_at_at__should_parse() {
  assert_tree!(
    MysqlDialect,
    "DELIMITER @@\nCREATE PROCEDURE p3() BEGIN SET @x = 1; END @@",
    r#"(CreateProcedureStatement
  (DelimiterLine "DELIMITER @@")
  (Newline "\n")
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordProcedure "PROCEDURE")
  (Whitespace " ")
  (Identifier "p3")
  (LParen "(")
  (RParen ")")
  (Whitespace " ")
  (KeywordBegin "BEGIN")
  (SetStatement
    (Whitespace " ")
    (KeywordSet "SET")
    (Whitespace " ")
    (At "@")
    (Identifier "x")
    (Whitespace " ")
    (Eq "=")
    (NumberLiteral
      (Whitespace " ")
      (Number "1")))
  (Semicolon ";")
  (Whitespace " ")
  (KeywordEnd "END"))"#
  );
}

#[test]
fn mysql__create_procedure__delimiter_tilde__should_parse() {
  assert_tree!(
    MysqlDialect,
    "DELIMITER ~\nCREATE PROCEDURE p4() BEGIN SELECT 1; END ~",
    r#"(CreateProcedureStatement
  (DelimiterLine "DELIMITER ~")
  (Newline "\n")
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordProcedure "PROCEDURE")
  (Whitespace " ")
  (Identifier "p4")
  (LParen "(")
  (RParen ")")
  (Whitespace " ")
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

#[test]
fn mysql__create_procedure__delimiter_dollar_dollar_reset__should_tokenize() {
  assert_token_stream!(
    MysqlDialect,
    "DELIMITER $$\nCREATE PROCEDURE p1() BEGIN SELECT 1; END $$\nDELIMITER ;\nSELECT 2;",
    r#"(DelimiterLine "DELIMITER $$")
(Newline "\n")
(KeywordCreate "CREATE")
(Whitespace " ")
(KeywordProcedure "PROCEDURE")
(Whitespace " ")
(Identifier "p1")
(LParen "(")
(RParen ")")
(Whitespace " ")
(KeywordBegin "BEGIN")
(Whitespace " ")
(KeywordSelect "SELECT")
(Whitespace " ")
(Number "1")
(Semicolon ";")
(Whitespace " ")
(KeywordEnd "END")
(Whitespace " ")
(CustomStatementDelimiter "$$")
(Newline "\n")
(DelimiterLine "DELIMITER ;")
(Newline "\n")
(KeywordSelect "SELECT")
(Whitespace " ")
(Number "2")
(Semicolon ";")
(Eof "")"#
  );
}
