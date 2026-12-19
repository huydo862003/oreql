use super::*;

/// Keywords wait, others usable as table and column names in DELETE
#[test]
fn mysql__delete__keywords_as_identifiers() {
  assert_tree!(
    MysqlDialect,
    "DELETE FROM wait WHERE others = 1",
    r#"(DeleteStatement
  (KeywordDelete "DELETE")
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (TableReference
        (Whitespace " ")
        (KeywordWait "wait"))))
  (WhereClause
    (Whitespace " ")
    (KeywordWhere "WHERE")
    (BinaryExpression
      (Whitespace " ")
      (KeywordOthers "others")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (NumberLiteral
        (Whitespace " ")
        (Number "1")))))"#
  );
}
