use super::*;

/// DuckDB UPDATE with FROM clause
#[test]
fn duckdb__update__from__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "UPDATE t SET col = src.val FROM src WHERE t.id = src.id",
    r#"(UpdateStatement
  (KeywordUpdate "UPDATE")
  (TableExpression
    (Whitespace " ")
    (Identifier "t"))
  (SetClause
    (Whitespace " ")
    (KeywordSet "SET")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "col")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (DotExpression
        (Whitespace " ")
        (Identifier "src")
        (Dot ".")
        (Identifier "val"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "src")))
  (WhereClause
    (Whitespace " ")
    (KeywordWhere "WHERE")
    (BinaryExpression
      (DotExpression
        (Whitespace " ")
        (Identifier "t")
        (Dot ".")
        (Identifier "id"))
      (Operator
        (Whitespace " ")
        (Eq "="))
      (DotExpression
        (Whitespace " ")
        (Identifier "src")
        (Dot ".")
        (Identifier "id")))))"#
  );
}
