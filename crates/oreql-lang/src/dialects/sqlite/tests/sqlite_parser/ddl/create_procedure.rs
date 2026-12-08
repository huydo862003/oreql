use super::*;

/* unsupported */

/// CREATE PROCEDURE is not supported in SQLite
#[test]
#[ignore]
fn create_procedure() {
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
