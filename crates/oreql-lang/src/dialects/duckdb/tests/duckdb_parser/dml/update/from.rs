use super::*;

#[test]
fn duckdb__update__from__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "UPDATE t SET t.name = s.name FROM src s WHERE t.id = s.id",
    r#"(UpdateStatement
  (KeywordUpdate "UPDATE")
  (TableExpression
    (Whitespace " ")
    (Identifier "t"))
  (SetClause
    (Whitespace " ")
    (KeywordSet "SET")
    (BinaryExpression
      (DotExpression
        (Whitespace " ")
        (Identifier "t")
        (Dot ".")
        (Identifier "name"))
      (Operator
        (Whitespace " ")
        (Eq "="))
      (DotExpression
        (Whitespace " ")
        (Identifier "s")
        (Dot ".")
        (Identifier "name"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (TableAliasExpression
        (Whitespace " ")
        (Identifier "src")
        (Whitespace " ")
        (Identifier "s"))))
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
        (Identifier "s")
        (Dot ".")
        (Identifier "id")))))"#
  );
}
