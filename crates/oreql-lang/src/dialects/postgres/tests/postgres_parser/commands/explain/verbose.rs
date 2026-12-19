use super::*;

/// EXPLAIN VERBOSE SELECT
#[test]
fn postgres__explain__verbose_with_select__should_parse() {
  assert_tree!(
    PostgresDialect,
    "EXPLAIN VERBOSE SELECT a FROM t",
    r#"(ExplainStatement
  (KeywordExplain "EXPLAIN")
  (ErrorNode
    (Whitespace " ")
    (Identifier "VERBOSE")
    (Whitespace " ")
    (KeywordSelect "SELECT")
    (Whitespace " ")
    (Identifier "a")
    (Whitespace " ")
    (KeywordFrom "FROM")
    (Whitespace " ")
    (Identifier "t")))"#
  );
}
