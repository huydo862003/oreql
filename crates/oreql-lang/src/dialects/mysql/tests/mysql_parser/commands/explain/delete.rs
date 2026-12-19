use super::*;

#[test]
fn mysql__explain_delete__should_parse() {
  assert_tree!(
    MysqlDialect,
    "EXPLAIN DELETE FROM users WHERE id = 1",
    r#"(ExplainStatement
  (KeywordExplain "EXPLAIN")
  (DeleteStatement
    (Whitespace " ")
    (KeywordDelete "DELETE")
    (FromClause
      (Whitespace " ")
      (KeywordFrom "FROM")
      (TableExpression
        (TableReference
          (Whitespace " ")
          (Identifier "users"))))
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
          (Number "1"))))))"#
  );
}
