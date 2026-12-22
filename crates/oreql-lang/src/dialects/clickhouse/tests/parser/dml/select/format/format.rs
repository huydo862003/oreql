use super::*;

/// ClickHouse `FORMAT FormatName` clause at end of SELECT
#[test]
fn clickhouse__select__format__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "SELECT id FROM t FORMAT TabSeparated",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "id")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t")))
  (FormatClause
    (Whitespace " ")
    (KeywordFormat "FORMAT")
    (Whitespace " ")
    (Identifier "TabSeparated")))"#
  );
}
