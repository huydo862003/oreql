use super::*;

/// BEGIN ATOMIC...END - ISO SQL T151 compound statement with ATOMIC keyword
#[test]
fn postgres__psm__compound_statement_atomic__should_parse() {
  assert_tree!(
    PostgresDialect,
    "BEGIN ATOMIC SELECT 1; END",
    r#"(ErrorNode
  (Whitespace " ")
  (Identifier "ATOMIC")
  (Whitespace " ")
  (KeywordSelect "SELECT")
  (Whitespace " ")
  (Number "1"))"#
  );
}

/// BEGIN ATOMIC with multiple statements: compound statement body
#[test]
fn postgres__psm__compound_statement_multi_stmt__should_parse() {
  assert_tree!(
    PostgresDialect,
    "BEGIN ATOMIC SET x = 1; SET y = 2; END",
    r#"(ErrorNode
  (Whitespace " ")
  (Identifier "ATOMIC")
  (Whitespace " ")
  (KeywordSet "SET")
  (Whitespace " ")
  (Identifier "x")
  (Whitespace " ")
  (Eq "=")
  (Whitespace " ")
  (Number "1"))"#
  );
}

#[test]
fn postgres__psm__compound_other__should_parse() {
  assert_tree!(
    PostgresDialect,
    "BEGIN DECLARE x INT DEFAULT 0; SET x = x + 1; END",
    r#"(ErrorNode
  (Whitespace " ")
  (KeywordDeclare "DECLARE")
  (Whitespace " ")
  (Identifier "x")
  (Whitespace " ")
  (KeywordInt "INT")
  (Whitespace " ")
  (KeywordDefault "DEFAULT")
  (Whitespace " ")
  (Number "0"))"#
  );
}
