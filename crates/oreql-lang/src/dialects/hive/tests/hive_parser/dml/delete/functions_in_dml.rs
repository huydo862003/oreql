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

#[test]
fn hive__delete__subquery_in_where__should_parse() {
  assert_tree!(
    HiveDialect,
    "DELETE FROM t WHERE id IN (SELECT id FROM src WHERE active = 1)",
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
    (InExpression
      (Whitespace " ")
      (Identifier "id")
      (Whitespace " ")
      (KeywordIn "IN")
      (Whitespace " ")
      (LParen "(")
      (SubqueryExpression
        (SelectStatement
          (SelectClause
            (KeywordSelect "SELECT")
            (SelectExpressionList
              (Whitespace " ")
              (Identifier "id")))
          (FromClause
            (Whitespace " ")
            (KeywordFrom "FROM")
            (TableExpression
              (Whitespace " ")
              (Identifier "src")))
          (WhereClause
            (Whitespace " ")
            (KeywordWhere "WHERE")
            (BinaryExpression
              (Whitespace " ")
              (Identifier "active")
              (Operator
                (Whitespace " ")
                (Eq "="))
              (NumberLiteral
                (Whitespace " ")
                (Number "1"))))))
      (RParen ")"))))"#
  );
}
