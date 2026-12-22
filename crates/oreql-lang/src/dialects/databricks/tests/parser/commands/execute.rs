use super::*;

/// Databricks EXECUTE IMMEDIATE
#[test]
fn databricks__commands__execute_immediate__basic__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "EXECUTE IMMEDIATE 'SELECT 1'",
    r#"(ExecuteImmediateStatement
  (KeywordExecute "EXECUTE")
  (Whitespace " ")
  (KeywordImmediate "IMMEDIATE")
  (StringLiteral
    (Whitespace " ")
    (String "'SELECT 1'")))"#
  );
}

/// Databricks EXECUTE IMMEDIATE INTO USING
#[test]
fn databricks__commands__execute_immediate__into_using__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "EXECUTE IMMEDIATE 'SELECT $1' INTO result USING 42 AS p1",
    r#"(ExecuteImmediateStatement
  (KeywordExecute "EXECUTE")
  (Whitespace " ")
  (KeywordImmediate "IMMEDIATE")
  (StringLiteral
    (Whitespace " ")
    (String "'SELECT $1'"))
  (Whitespace " ")
  (KeywordInto "INTO")
  (Whitespace " ")
  (Identifier "result")
  (Whitespace " ")
  (KeywordUsing "USING")
  (NumberLiteral
    (Whitespace " ")
    (Number "42"))
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (Identifier "p1"))"#
  );
}
