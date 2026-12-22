use super::*;

#[test]
fn mysql__update__multi_table_join__should_parse() {
  assert_tree!(
    MysqlDialect,
    "UPDATE t1 JOIN t2 ON t1.id = t2.id SET t1.v = t2.v",
    r#"(UpdateStatement
  (KeywordUpdate "UPDATE")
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
          (Identifier "id")))))
  (SetClause
    (Whitespace " ")
    (KeywordSet "SET")
    (BinaryExpression
      (DotExpression
        (Whitespace " ")
        (Identifier "t1")
        (Dot ".")
        (Identifier "v"))
      (Operator
        (Whitespace " ")
        (Eq "="))
      (DotExpression
        (Whitespace " ")
        (Identifier "t2")
        (Dot ".")
        (Identifier "v")))))"#
  );
}

#[test]
fn mysql__update__multi_table__inner_join__should_parse() {
  assert_tree!(
    MysqlDialect,
    "UPDATE t1 INNER JOIN t2 ON t1.id = t2.id SET t1.v = t2.v WHERE t1.active = 1",
    r#"(UpdateStatement
  (KeywordUpdate "UPDATE")
  (JoinExpression
    (TableExpression
      (Whitespace " ")
      (Identifier "t1"))
    (Whitespace " ")
    (KeywordInner "INNER")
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
          (Identifier "id")))))
  (SetClause
    (Whitespace " ")
    (KeywordSet "SET")
    (BinaryExpression
      (DotExpression
        (Whitespace " ")
        (Identifier "t1")
        (Dot ".")
        (Identifier "v"))
      (Operator
        (Whitespace " ")
        (Eq "="))
      (DotExpression
        (Whitespace " ")
        (Identifier "t2")
        (Dot ".")
        (Identifier "v"))))
  (WhereClause
    (Whitespace " ")
    (KeywordWhere "WHERE")
    (BinaryExpression
      (DotExpression
        (Whitespace " ")
        (Identifier "t1")
        (Dot ".")
        (Identifier "active"))
      (Operator
        (Whitespace " ")
        (Eq "="))
      (NumberLiteral
        (Whitespace " ")
        (Number "1")))))"#
  );
}

#[test]
fn mysql__update__multi_table__left_join__should_parse() {
  assert_tree!(
    MysqlDialect,
    "UPDATE t1 LEFT JOIN t2 ON t1.id = t2.id SET t1.v = t2.v",
    r#"(UpdateStatement
  (KeywordUpdate "UPDATE")
  (JoinExpression
    (TableExpression
      (Whitespace " ")
      (Identifier "t1"))
    (Whitespace " ")
    (KeywordLeft "LEFT")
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
          (Identifier "id")))))
  (SetClause
    (Whitespace " ")
    (KeywordSet "SET")
    (BinaryExpression
      (DotExpression
        (Whitespace " ")
        (Identifier "t1")
        (Dot ".")
        (Identifier "v"))
      (Operator
        (Whitespace " ")
        (Eq "="))
      (DotExpression
        (Whitespace " ")
        (Identifier "t2")
        (Dot ".")
        (Identifier "v")))))"#
  );
}

#[test]
fn mysql__update__multi_table__set_multiple__should_parse() {
  assert_tree!(
    MysqlDialect,
    "UPDATE t1 JOIN t2 ON t1.id = t2.id SET t1.a = t2.a, t1.b = t2.b",
    r#"(UpdateStatement
  (KeywordUpdate "UPDATE")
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
          (Identifier "id")))))
  (SetClause
    (Whitespace " ")
    (KeywordSet "SET")
    (BinaryExpression
      (DotExpression
        (Whitespace " ")
        (Identifier "t1")
        (Dot ".")
        (Identifier "a"))
      (Operator
        (Whitespace " ")
        (Eq "="))
      (DotExpression
        (Whitespace " ")
        (Identifier "t2")
        (Dot ".")
        (Identifier "a")))
    (Comma ",")
    (BinaryExpression
      (DotExpression
        (Whitespace " ")
        (Identifier "t1")
        (Dot ".")
        (Identifier "b"))
      (Operator
        (Whitespace " ")
        (Eq "="))
      (DotExpression
        (Whitespace " ")
        (Identifier "t2")
        (Dot ".")
        (Identifier "b")))))"#
  );
}

#[test]
fn mysql__update__multi_table__cross_update__should_parse() {
  assert_tree!(
    MysqlDialect,
    "UPDATE t1, t2 SET t1.v = t2.v WHERE t1.id = t2.id",
    r#"(UpdateStatement
  (KeywordUpdate "UPDATE")
  (TableExpression
    (Whitespace " ")
    (Identifier "t1"))
  (Comma ",")
  (TableExpression
    (Whitespace " ")
    (Identifier "t2"))
  (SetClause
    (Whitespace " ")
    (KeywordSet "SET")
    (BinaryExpression
      (DotExpression
        (Whitespace " ")
        (Identifier "t1")
        (Dot ".")
        (Identifier "v"))
      (Operator
        (Whitespace " ")
        (Eq "="))
      (DotExpression
        (Whitespace " ")
        (Identifier "t2")
        (Dot ".")
        (Identifier "v"))))
  (WhereClause
    (Whitespace " ")
    (KeywordWhere "WHERE")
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
        (Identifier "id")))))"#
  );
}
