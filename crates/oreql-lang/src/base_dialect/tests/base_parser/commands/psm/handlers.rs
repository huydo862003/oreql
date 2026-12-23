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
