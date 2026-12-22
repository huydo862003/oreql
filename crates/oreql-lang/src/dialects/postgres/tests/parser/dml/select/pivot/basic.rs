use super::*;

/// PIVOT is not supported in PostgreSQL - PIVOT tokenizes as Identifier and becomes a table alias
#[test]
fn postgres__select__pivot__parses_as_table_alias() {
  assert_tree!(
    PostgresDialect,
    "SELECT * FROM sales PIVOT (amount FOR quarter IN (q1, q2)) AS p",
    r#"(ErrorNode
  (RParen ")")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (Identifier "p"))"#
  );
}
