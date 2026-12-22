use super::*;

#[test]
fn hive__update__keywords_as_table_and_column_names__should_parse() {
  assert_tree!(
    HiveDialect,
    "UPDATE show SET location = 'us-east', format = 'orc' WHERE overwrite = 1",
    r#"(UpdateStatement
  (KeywordUpdate "UPDATE")
  (TableExpression
    (Whitespace " ")
    (KeywordShow "show"))
  (SetClause
    (Whitespace " ")
    (KeywordSet "SET")
    (BinaryExpression
      (Whitespace " ")
      (KeywordLocation "location")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (StringLiteral
        (Whitespace " ")
        (String "'us-east'")))
    (Comma ",")
    (BinaryExpression
      (Whitespace " ")
      (KeywordFormat "format")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (StringLiteral
        (Whitespace " ")
        (String "'orc'"))))
  (WhereClause
    (Whitespace " ")
    (KeywordWhere "WHERE")
    (BinaryExpression
      (Whitespace " ")
      (KeywordOverwrite "overwrite")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (NumberLiteral
        (Whitespace " ")
        (Number "1")))))"#
  );
}
