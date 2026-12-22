use super::*;

/// DECLARE HANDLER - ISO SQL PSM exception handler
#[test]
fn postgres__psm__declare_handler__should_parse() {
  assert_tree!(
    PostgresDialect,
    "DECLARE CONTINUE HANDLER FOR SQLEXCEPTION SELECT 'error'",
    r#"(ErrorNode
  (Whitespace " ")
  (KeywordFor "FOR")
  (Whitespace " ")
  (Identifier "SQLEXCEPTION")
  (Whitespace " ")
  (KeywordSelect "SELECT")
  (Whitespace " ")
  (String "'error'"))"#
  );
}

#[test]
fn postgres__psm__handler_exit__should_parse() {
  assert_tree!(
    PostgresDialect,
    "DECLARE EXIT HANDLER FOR NOT FOUND SET done = 1",
    r#"(ErrorNode
  (Whitespace " ")
  (KeywordFor "FOR")
  (Whitespace " ")
  (KeywordNot "NOT")
  (Whitespace " ")
  (Identifier "FOUND")
  (Whitespace " ")
  (KeywordSet "SET")
  (Whitespace " ")
  (Identifier "done")
  (Whitespace " ")
  (Eq "=")
  (Whitespace " ")
  (Number "1"))"#
  );
}

#[test]
fn postgres__psm__handler_sqlstate__should_parse() {
  assert_tree!(
    PostgresDialect,
    "DECLARE CONTINUE HANDLER FOR SQLSTATE '23000' BEGIN ROLLBACK; END",
    r#"(ErrorNode
  (Whitespace " ")
  (KeywordFor "FOR")
  (Whitespace " ")
  (Identifier "SQLSTATE")
  (Whitespace " ")
  (String "'23000'")
  (Whitespace " ")
  (KeywordBegin "BEGIN")
  (Whitespace " ")
  (KeywordRollback "ROLLBACK"))"#
  );
}
