use super::*;

#[test]
fn redshift__join__self__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "SELECT e1.name, e2.name FROM employees e1 JOIN employees e2 ON e1.manager_id = e2.id",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (DotExpression
        (Whitespace " ")
        (Identifier "e1")
        (Dot ".")
        (Identifier "name"))
      (Comma ",")
      (DotExpression
        (Whitespace " ")
        (Identifier "e2")
        (Dot ".")
        (Identifier "name"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (JoinExpression
      (TableExpression
        (TableAliasExpression
          (Whitespace " ")
          (Identifier "employees")
          (Whitespace " ")
          (Identifier "e1")))
      (Whitespace " ")
      (KeywordJoin "JOIN")
      (TableExpression
        (TableAliasExpression
          (Whitespace " ")
          (Identifier "employees")
          (Whitespace " ")
          (Identifier "e2")))
      (JoinOnClause
        (Whitespace " ")
        (KeywordOn "ON")
        (BinaryExpression
          (DotExpression
            (Whitespace " ")
            (Identifier "e1")
            (Dot ".")
            (Identifier "manager_id"))
          (Operator
            (Whitespace " ")
            (Eq "="))
          (DotExpression
            (Whitespace " ")
            (Identifier "e2")
            (Dot ".")
            (Identifier "id")))))))"#
  );
}

#[test]
fn redshift__join__multi_condition__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "SELECT * FROM t1 JOIN t2 ON t1.id = t2.id AND t1.type = t2.type",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (StarExpression
        (Whitespace " ")
        (Star "*"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (JoinExpression
      (TableExpression
        (Whitespace " ")
        (Identifier "t1"))
      (Whitespace " ")
      (KeywordJoin "JOIN")
      (TableExpression
        (Whitespace " ")
        (Identifier "t2"))
      (JoinOnClause
        (Whitespace " ")
        (KeywordOn "ON")
        (BinaryExpression
          (BinaryExpression
            (DotExpression
              (Whitespace " ")
              (Identifier "t1")
              (Dot ".")
              (Identifier "id"))
            (Operator
              (Whitespace " ")
              (Eq "="))
            (DotExpression
              (Whitespace " ")
              (Identifier "t2")
              (Dot ".")
              (Identifier "id")))
          (Operator
            (Whitespace " ")
            (KeywordAnd "AND"))
          (BinaryExpression
            (DotExpression
              (Whitespace " ")
              (Identifier "t1")
              (Dot ".")
              (KeywordType "type"))
            (Operator
              (Whitespace " ")
              (Eq "="))
            (DotExpression
              (Whitespace " ")
              (Identifier "t2")
              (Dot ".")
              (KeywordType "type"))))))))"#
  );
}

#[test]
fn redshift__join__subquery__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "SELECT * FROM t1 JOIN (SELECT id FROM t2) sub ON t1.id = sub.id",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (StarExpression
        (Whitespace " ")
        (Star "*"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (JoinExpression
      (TableExpression
        (Whitespace " ")
        (Identifier "t1"))
      (Whitespace " ")
      (KeywordJoin "JOIN")
      (TableExpression
        (TableAliasExpression
          (SubqueryExpression
            (Whitespace " ")
            (LParen "(")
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
                  (Identifier "t2"))))
            (RParen ")"))
          (Whitespace " ")
          (Identifier "sub")))
      (JoinOnClause
        (Whitespace " ")
        (KeywordOn "ON")
        (BinaryExpression
          (DotExpression
            (Whitespace " ")
            (Identifier "t1")
            (Dot ".")
            (Identifier "id"))
          (Operator
            (Whitespace " ")
            (Eq "="))
          (DotExpression
            (Whitespace " ")
            (Identifier "sub")
            (Dot ".")
            (Identifier "id")))))))"#
  );
}
