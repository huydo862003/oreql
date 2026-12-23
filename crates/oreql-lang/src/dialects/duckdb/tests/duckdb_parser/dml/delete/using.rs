use super::*;

#[test]
fn duckdb__delete__using__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "DELETE FROM t USING other WHERE t.id = other.t_id",
    r#"(DeleteStatement
  (KeywordDelete "DELETE")
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t")))
  (UsingClause
    (Whitespace " ")
    (KeywordUsing "USING")
    (TableExpression
      (Whitespace " ")
      (Identifier "other")))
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
        (Identifier "other")
        (Dot ".")
        (Identifier "t_id")))))"#
  );
}
