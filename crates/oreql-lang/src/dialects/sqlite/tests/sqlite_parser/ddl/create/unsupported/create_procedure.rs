use super::*;

/// CREATE PROCEDURE is not supported in SQLite
#[test]
fn sqlite__create_procedure_statement__when_used__should_produce_error_node() {
  assert_tree!(
    SqliteDialect,
    "CREATE PROCEDURE myproc() BEGIN END",
    r#"(ErrorNode
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordProcedure "PROCEDURE")
  (Whitespace " ")
  (Identifier "myproc")
  (LParen "(")
  (RParen ")")
  (Whitespace " ")
  (KeywordBegin "BEGIN")
  (Whitespace " ")
  (KeywordEnd "END"))"#
  );
}
