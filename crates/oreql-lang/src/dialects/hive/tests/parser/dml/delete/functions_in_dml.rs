use super::*;

#[test]
fn hive__delete__function_in_where__should_parse() {
  assert_tree!(
    HiveDialect,
    "DELETE FROM t WHERE LOWER(name) = 'admin'",
    r#"(DeleteStatement
  (KeywordDelete "DELETE")
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t")))
  (WhereClause
    (Whitespace " ")
    (KeywordWhere "WHERE")
    (BinaryExpression
      (CallExpression
        (Whitespace " ")
        (Identifier "LOWER")
        (LParen "(")
        (Identifier "name")
        (RParen ")"))
      (Operator
        (Whitespace " ")
        (Eq "="))
      (StringLiteral
        (Whitespace " ")
        (String "'admin'")))))"#
  );
}
