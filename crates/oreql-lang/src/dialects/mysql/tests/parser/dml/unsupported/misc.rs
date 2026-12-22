use super::*;

/// MySQL does not support SELECT TOP: it uses LIMIT instead
#[test]
fn mysql__unsupported__select_top__should_parse_as_error() {
  assert_tree!(
    MysqlDialect,
    "SELECT TOP 10 * FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "TOP")))
  (ErrorNode
    (Whitespace " ")
    (Number "10")
    (Whitespace " ")
    (Star "*")
    (Whitespace " ")
    (KeywordFrom "FROM")
    (Whitespace " ")
    (Identifier "t")))"#
  );
}
