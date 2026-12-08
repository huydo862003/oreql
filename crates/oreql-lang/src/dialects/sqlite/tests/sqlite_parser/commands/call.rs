use super::*;

/* unsupported */

/// CALL statement is not supported in SQLite
#[test]
#[ignore]
fn call_procedure() {
  assert_tree!(
    SqliteDialect,
    "CALL myproc()",
    r#"(ErrorNode
  (KeywordCall "CALL")
  (Whitespace " ")
  (Identifier "myproc")
  (LParen "(")
  (RParen ")"))"#
  );
}
