use super::*;

#[test]
fn base__delete__keyword_absolute_as_table_name() {
  assert_tree!(
    "DELETE FROM absolute WHERE relative = 1",
    r#"(DeleteStatement
  (KeywordDelete "DELETE")
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (TableReference
        (Whitespace " ")
        (KeywordAbsolute "absolute"))))
  (WhereClause
    (Whitespace " ")
    (KeywordWhere "WHERE")
    (BinaryExpression
      (Whitespace " ")
      (KeywordRelative "relative")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (NumberLiteral
        (Whitespace " ")
        (Number "1")))))"#
  );
}
