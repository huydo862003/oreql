use super::*;

#[test]
fn mysql__delete__multi_table_join__should_parse() {
  assert_tree!(
    MysqlDialect,
    "DELETE t1 FROM t1 JOIN t2 ON t1.id = t2.id WHERE t2.flag = 1",
    r#"(DeleteStatement
  (KeywordDelete "DELETE")
  (Whitespace " ")
  (Identifier "t1")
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
            (Identifier "id"))))))
  (WhereClause
    (Whitespace " ")
    (KeywordWhere "WHERE")
    (BinaryExpression
      (DotExpression
        (Whitespace " ")
        (Identifier "t2")
        (Dot ".")
        (Identifier "flag"))
      (Operator
        (Whitespace " ")
        (Eq "="))
      (NumberLiteral
        (Whitespace " ")
        (Number "1")))))"#
  );
}

#[test]
fn mysql__delete__multi_table_using__should_parse() {
  assert_tree!(
    MysqlDialect,
    "DELETE t1 FROM t1, t2 WHERE t1.id = t2.id AND t2.active = 1",
    r#"(DeleteStatement
  (KeywordDelete "DELETE")
  (Whitespace " ")
  (Identifier "t1")
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t1"))
    (Comma ",")
    (TableExpression
      (Whitespace " ")
      (Identifier "t2")))
  (WhereClause
    (Whitespace " ")
    (KeywordWhere "WHERE")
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
          (Identifier "t2")
          (Dot ".")
          (Identifier "active"))
        (Operator
          (Whitespace " ")
          (Eq "="))
        (NumberLiteral
          (Whitespace " ")
          (Number "1"))))))"#
  );
}

#[test]
fn mysql__delete__multi_table_schema__should_parse() {
  assert_tree!(
    MysqlDialect,
    "DELETE db.t1, db.t2 FROM db.t1 JOIN db.t2 ON t1.id = t2.id",
    r#"(DeleteStatement
  (KeywordDelete "DELETE")
  (DotExpression
    (Whitespace " ")
    (Identifier "db")
    (Dot ".")
    (Identifier "t1"))
  (Comma ",")
  (DotExpression
    (Whitespace " ")
    (Identifier "db")
    (Dot ".")
    (Identifier "t2"))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (JoinExpression
      (TableExpression
        (DotExpression
          (Whitespace " ")
          (Identifier "db")
          (Dot ".")
          (Identifier "t1")))
      (Whitespace " ")
      (KeywordJoin "JOIN")
      (TableExpression
        (DotExpression
          (Whitespace " ")
          (Identifier "db")
          (Dot ".")
          (Identifier "t2")))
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
            (Identifier "t2")
            (Dot ".")
            (Identifier "id")))))))"#
  );
}
