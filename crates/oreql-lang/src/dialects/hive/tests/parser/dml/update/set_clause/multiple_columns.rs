use super::*;

#[test]
fn hive__update__multiple_columns__should_parse() {
  assert_tree!(
    HiveDialect,
    "UPDATE t SET a = 1, b = 'x' WHERE id = 1",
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
      (Identifier "a")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (NumberLiteral
        (Whitespace " ")
        (Number "1")))
    (Comma ",")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "b")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (StringLiteral
        (Whitespace " ")
        (String "'x'"))))
  (WhereClause
    (Whitespace " ")
    (KeywordWhere "WHERE")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "id")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (NumberLiteral
        (Whitespace " ")
        (Number "1")))))"#
  );
}
