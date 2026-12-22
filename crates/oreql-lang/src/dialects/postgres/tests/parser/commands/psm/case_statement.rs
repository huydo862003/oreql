use super::*;

/// CASE ... WHEN ... THEN stmts END CASE - ISO SQL PSM searched case statement
#[test]
fn postgres__psm__case_statement_searched__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CASE WHEN x > 0 THEN SELECT 1; ELSE SELECT 0; END CASE",
    r#"(ErrorNode
  (KeywordCase "CASE")
  (Whitespace " ")
  (KeywordWhen "WHEN")
  (Whitespace " ")
  (Identifier "x")
  (Whitespace " ")
  (Gt ">")
  (Whitespace " ")
  (Number "0")
  (Whitespace " ")
  (KeywordThen "THEN")
  (Whitespace " ")
  (KeywordSelect "SELECT")
  (Whitespace " ")
  (Number "1"))"#
  );
}

/// CASE val WHEN ... THEN stmts END CASE - ISO SQL PSM simple case statement
#[test]
fn postgres__psm__case_statement_simple__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CASE status WHEN 1 THEN SELECT 'active'; WHEN 2 THEN SELECT 'inactive'; END CASE",
    r#"(ErrorNode
  (KeywordCase "CASE")
  (Whitespace " ")
  (Identifier "status")
  (Whitespace " ")
  (KeywordWhen "WHEN")
  (Whitespace " ")
  (Number "1")
  (Whitespace " ")
  (KeywordThen "THEN")
  (Whitespace " ")
  (KeywordSelect "SELECT")
  (Whitespace " ")
  (String "'active'"))"#
  );
}

#[test]
fn postgres__psm__case_other__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CASE status WHEN 'A' THEN SET result = 1; WHEN 'B' THEN SET result = 2; END CASE",
    r#"(ErrorNode
  (KeywordCase "CASE")
  (Whitespace " ")
  (Identifier "status")
  (Whitespace " ")
  (KeywordWhen "WHEN")
  (Whitespace " ")
  (String "'A'")
  (Whitespace " ")
  (KeywordThen "THEN")
  (Whitespace " ")
  (KeywordSet "SET")
  (Whitespace " ")
  (Identifier "result")
  (Whitespace " ")
  (Eq "=")
  (Whitespace " ")
  (Number "1"))"#
  );
}
