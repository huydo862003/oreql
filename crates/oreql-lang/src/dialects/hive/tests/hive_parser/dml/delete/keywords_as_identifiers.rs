use super::*;

#[test]
fn hive__delete__keywords_as_table_name__should_parse() {
  assert_tree!(
    HiveDialect,
    "DELETE FROM show WHERE location = 'us-east'",
    r#"(DeleteStatement
  (KeywordDelete "DELETE")
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (KeywordShow "show")))
  (WhereClause
    (Whitespace " ")
    (KeywordWhere "WHERE")
    (BinaryExpression
      (Whitespace " ")
      (KeywordLocation "location")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (StringLiteral
        (Whitespace " ")
        (String "'us-east'")))))"#
  );
}
