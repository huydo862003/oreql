use super::*;

/// DECLARE HANDLER - ISO SQL PSM exception handler
#[test]
fn base__psm__declare_handler__should_parse() {
  assert_tree!(
    "DECLARE CONTINUE HANDLER FOR SQLEXCEPTION SELECT 'error'",
    r#"(DeclareHandlerStatement
  (KeywordDeclare "DECLARE")
  (Whitespace " ")
  (Identifier "CONTINUE")
  (Whitespace " ")
  (KeywordHandler "HANDLER")
  (Whitespace " ")
  (KeywordFor "FOR")
  (Whitespace " ")
  (Identifier "SQLEXCEPTION")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (StringLiteral
          (Whitespace " ")
          (String "'error'"))))))"#
  );
}

#[test]
fn base__psm__handler_exit__should_parse() {
  assert_tree!(
    "DECLARE EXIT HANDLER FOR NOT FOUND SET done = 1",
    r#"(DeclareHandlerStatement
  (KeywordDeclare "DECLARE")
  (Whitespace " ")
  (Identifier "EXIT")
  (Whitespace " ")
  (KeywordHandler "HANDLER")
  (Whitespace " ")
  (KeywordFor "FOR")
  (Whitespace " ")
  (KeywordNot "NOT")
  (Whitespace " ")
  (Identifier "FOUND")
  (SetStatement
    (Whitespace " ")
    (KeywordSet "SET")
    (Whitespace " ")
    (Identifier "done")
    (Whitespace " ")
    (Eq "=")
    (NumberLiteral
      (Whitespace " ")
      (Number "1"))))"#
  );
}

#[test]
fn base__psm__handler_sqlstate__should_parse() {
  assert_tree!(
    "DECLARE CONTINUE HANDLER FOR SQLSTATE '23000' BEGIN ROLLBACK; END",
    r#"(DeclareHandlerStatement
  (KeywordDeclare "DECLARE")
  (Whitespace " ")
  (Identifier "CONTINUE")
  (Whitespace " ")
  (KeywordHandler "HANDLER")
  (Whitespace " ")
  (KeywordFor "FOR")
  (Whitespace " ")
  (Identifier "SQLSTATE")
  (Whitespace " ")
  (String "'23000'")
  (BeginStatement
    (Whitespace " ")
    (KeywordBegin "BEGIN"))
  (ErrorNode
    (Whitespace " ")
    (KeywordRollback "ROLLBACK")))"#
  );
}
