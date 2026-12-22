use super::*;

/// MySQL UPDATE LOW_PRIORITY IGNORE modifiers
#[test]
fn mysql__update__low_priority_ignore__should_parse() {
  assert_tree!(
    MysqlDialect,
    "UPDATE LOW_PRIORITY IGNORE t SET a = 1 WHERE b = 2",
    r#"(UpdateStatement
  (KeywordUpdate "UPDATE")
  (Whitespace " ")
  (KeywordLowPriority "LOW_PRIORITY")
  (Whitespace " ")
  (KeywordIgnore "IGNORE")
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
        (Number "1"))))
  (WhereClause
    (Whitespace " ")
    (KeywordWhere "WHERE")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "b")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (NumberLiteral
        (Whitespace " ")
        (Number "2")))))"#
  );
}
