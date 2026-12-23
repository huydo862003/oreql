use super::*;

/// CREATE TABLE AS SELECT to create a table from a query
#[test]
fn sqlite__create_table__as_select__should_parse() {
  assert_tree!(
    SqliteDialect,
    "CREATE TABLE t AS SELECT 1",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordAs "AS")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (NumberLiteral
          (Whitespace " ")
          (Number "1"))))))"#
  );
}
