use super::*;

/* INNER JOIN */

/// SELECT with INNER JOIN and ON condition
#[test]
fn mysql__inner_join() {
  assert_tree!(
    MysqlDialect,
    "SELECT a FROM t INNER JOIN s ON t.id = s.id",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (ColumnReference
      (Whitespace " ")
      (Identifier "a")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (JoinExpression
      (TableExpression
        (TableReference
          (Whitespace " ")
          (Identifier "t")))
      (Whitespace " ")
      (KeywordInner "INNER")
      (Whitespace " ")
      (KeywordJoin "JOIN")
      (TableExpression
        (TableReference
          (Whitespace " ")
          (Identifier "s")))
      (JoinOnClause
        (Whitespace " ")
        (KeywordOn "ON")
        (BinaryExpression
          (DotExpression
            (Whitespace " ")
            (Identifier "t")
            (Dot ".")
            (Identifier "id"))
          (Operator
            (Whitespace " ")
            (Eq "="))
          (DotExpression
            (Whitespace " ")
            (Identifier "s")
            (Dot ".")
            (Identifier "id")))))))"#
  );
}

/// SELECT with INNER JOIN and USING clause
#[test]
fn mysql__inner_join_using() {
  assert_tree!(
    MysqlDialect,
    "SELECT * FROM t INNER JOIN s USING (id)",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (StarExpression
      (Whitespace " ")
      (Star "*")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (JoinExpression
      (TableExpression
        (TableReference
          (Whitespace " ")
          (Identifier "t")))
      (Whitespace " ")
      (KeywordInner "INNER")
      (Whitespace " ")
      (KeywordJoin "JOIN")
      (TableExpression
        (TableReference
          (Whitespace " ")
          (Identifier "s")))
      (JoinUsingClause
        (Whitespace " ")
        (KeywordUsing "USING")
        (Whitespace " ")
        (LParen "(")
        (ColumnReference
          (Identifier "id"))
        (RParen ")")))))"#
  );
}

/// SELECT with bare JOIN and USING clause
#[test]
fn mysql__join_using() {
  assert_tree!(
    MysqlDialect,
    "SELECT a FROM t JOIN s USING (id)",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (ColumnReference
      (Whitespace " ")
      (Identifier "a")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (JoinExpression
      (TableExpression
        (TableReference
          (Whitespace " ")
          (Identifier "t")))
      (Whitespace " ")
      (KeywordJoin "JOIN")
      (TableExpression
        (TableReference
          (Whitespace " ")
          (Identifier "s")))
      (JoinUsingClause
        (Whitespace " ")
        (KeywordUsing "USING")
        (Whitespace " ")
        (LParen "(")
        (ColumnReference
          (Identifier "id"))
        (RParen ")")))))"#
  );
}

/* LEFT JOIN */

/// SELECT with LEFT JOIN and ON condition
#[test]
fn mysql__left_join() {
  assert_tree!(
    MysqlDialect,
    "SELECT a FROM t LEFT JOIN s ON t.id = s.id",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (ColumnReference
      (Whitespace " ")
      (Identifier "a")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (JoinExpression
      (TableExpression
        (TableReference
          (Whitespace " ")
          (Identifier "t")))
      (Whitespace " ")
      (KeywordLeft "LEFT")
      (Whitespace " ")
      (KeywordJoin "JOIN")
      (TableExpression
        (TableReference
          (Whitespace " ")
          (Identifier "s")))
      (JoinOnClause
        (Whitespace " ")
        (KeywordOn "ON")
        (BinaryExpression
          (DotExpression
            (Whitespace " ")
            (Identifier "t")
            (Dot ".")
            (Identifier "id"))
          (Operator
            (Whitespace " ")
            (Eq "="))
          (DotExpression
            (Whitespace " ")
            (Identifier "s")
            (Dot ".")
            (Identifier "id")))))))"#
  );
}

/* CROSS JOIN */

/// SELECT with CROSS JOIN without condition
#[test]
fn mysql__cross_join() {
  assert_tree!(
    MysqlDialect,
    "SELECT a FROM t CROSS JOIN s",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (ColumnReference
      (Whitespace " ")
      (Identifier "a")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (JoinExpression
      (TableExpression
        (TableReference
          (Whitespace " ")
          (Identifier "t")))
      (Whitespace " ")
      (KeywordCross "CROSS")
      (Whitespace " ")
      (KeywordJoin "JOIN")
      (TableExpression
        (TableReference
          (Whitespace " ")
          (Identifier "s"))))))"#
  );
}

/* RIGHT JOIN */

/// SELECT with RIGHT JOIN and ON condition
#[test]
fn mysql__right_join() {
  assert_tree!(
    MysqlDialect,
    "SELECT a FROM t RIGHT JOIN s ON t.id = s.id",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (ColumnReference
      (Whitespace " ")
      (Identifier "a")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (JoinExpression
      (TableExpression
        (TableReference
          (Whitespace " ")
          (Identifier "t")))
      (Whitespace " ")
      (KeywordRight "RIGHT")
      (Whitespace " ")
      (KeywordJoin "JOIN")
      (TableExpression
        (TableReference
          (Whitespace " ")
          (Identifier "s")))
      (JoinOnClause
        (Whitespace " ")
        (KeywordOn "ON")
        (BinaryExpression
          (DotExpression
            (Whitespace " ")
            (Identifier "t")
            (Dot ".")
            (Identifier "id"))
          (Operator
            (Whitespace " ")
            (Eq "="))
          (DotExpression
            (Whitespace " ")
            (Identifier "s")
            (Dot ".")
            (Identifier "id")))))))"#
  );
}
