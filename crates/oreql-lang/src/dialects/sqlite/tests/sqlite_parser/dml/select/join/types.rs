use super::*;

/* INNER JOIN */

/// SELECT with INNER JOIN and ON condition
#[test]
fn sqlite__inner_join() {
  assert_tree!(
    SqliteDialect,
    "SELECT a FROM t INNER JOIN s ON t.id = s.id",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "a")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (JoinExpression
      (TableExpression
        (Whitespace " ")
        (Identifier "t"))
      (Whitespace " ")
      (KeywordInner "INNER")
      (Whitespace " ")
      (KeywordJoin "JOIN")
      (TableExpression
        (Whitespace " ")
        (Identifier "s"))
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
fn sqlite__inner_join_using() {
  assert_tree!(
    SqliteDialect,
    "SELECT * FROM t INNER JOIN s USING (id)",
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
        (Identifier "t"))
      (Whitespace " ")
      (KeywordInner "INNER")
      (Whitespace " ")
      (KeywordJoin "JOIN")
      (TableExpression
        (Whitespace " ")
        (Identifier "s"))
      (JoinUsingClause
        (Whitespace " ")
        (KeywordUsing "USING")
        (Whitespace " ")
        (LParen "(")
        (Identifier "id")
        (RParen ")")))))"#
  );
}

/// SELECT with bare JOIN and USING clause
#[test]
fn sqlite__join_using() {
  assert_tree!(
    SqliteDialect,
    "SELECT a FROM t JOIN s USING (id)",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "a")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (JoinExpression
      (TableExpression
        (Whitespace " ")
        (Identifier "t"))
      (Whitespace " ")
      (KeywordJoin "JOIN")
      (TableExpression
        (Whitespace " ")
        (Identifier "s"))
      (JoinUsingClause
        (Whitespace " ")
        (KeywordUsing "USING")
        (Whitespace " ")
        (LParen "(")
        (Identifier "id")
        (RParen ")")))))"#
  );
}

/* LEFT JOIN */

/// SELECT with LEFT JOIN and ON condition
#[test]
fn sqlite__left_join() {
  assert_tree!(
    SqliteDialect,
    "SELECT a FROM t LEFT JOIN s ON t.id = s.id",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "a")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (JoinExpression
      (TableExpression
        (Whitespace " ")
        (Identifier "t"))
      (Whitespace " ")
      (KeywordLeft "LEFT")
      (Whitespace " ")
      (KeywordJoin "JOIN")
      (TableExpression
        (Whitespace " ")
        (Identifier "s"))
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
fn sqlite__cross_join() {
  assert_tree!(
    SqliteDialect,
    "SELECT a FROM t CROSS JOIN s",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "a")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (JoinExpression
      (TableExpression
        (Whitespace " ")
        (Identifier "t"))
      (Whitespace " ")
      (KeywordCross "CROSS")
      (Whitespace " ")
      (KeywordJoin "JOIN")
      (TableExpression
        (Whitespace " ")
        (Identifier "s")))))"#
  );
}

/* NATURAL JOIN */

/// SELECT with NATURAL JOIN without condition
#[test]
fn sqlite__natural_join() {
  assert_tree!(
    SqliteDialect,
    "SELECT a FROM t NATURAL JOIN s",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "a")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (JoinExpression
      (TableExpression
        (Whitespace " ")
        (Identifier "t"))
      (Whitespace " ")
      (KeywordNatural "NATURAL")
      (Whitespace " ")
      (KeywordJoin "JOIN")
      (TableExpression
        (Whitespace " ")
        (Identifier "s")))))"#
  );
}

/* RIGHT JOIN */

/// SELECT with RIGHT JOIN (supported since SQLite 3.39)
#[test]
fn sqlite__right_join() {
  assert_tree!(
    SqliteDialect,
    "SELECT a FROM t RIGHT JOIN s ON t.id = s.id",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "a")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (JoinExpression
      (TableExpression
        (Whitespace " ")
        (Identifier "t"))
      (Whitespace " ")
      (KeywordRight "RIGHT")
      (Whitespace " ")
      (KeywordJoin "JOIN")
      (TableExpression
        (Whitespace " ")
        (Identifier "s"))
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

/* FULL OUTER JOIN */

/// SELECT with FULL OUTER JOIN (supported since SQLite 3.39)
#[test]
fn sqlite__full_outer_join() {
  assert_tree!(
    SqliteDialect,
    "SELECT a FROM t FULL OUTER JOIN s ON t.id = s.id",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "a")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (JoinExpression
      (TableExpression
        (Whitespace " ")
        (Identifier "t"))
      (Whitespace " ")
      (KeywordFull "FULL")
      (Whitespace " ")
      (KeywordOuter "OUTER")
      (Whitespace " ")
      (KeywordJoin "JOIN")
      (TableExpression
        (Whitespace " ")
        (Identifier "s"))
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

#[test]
fn sqlite__join_using__should_parse() {
  assert_tree!(
    SqliteDialect,
    "SELECT * FROM t1 JOIN t2 USING (id)",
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
      (JoinUsingClause
        (Whitespace " ")
        (KeywordUsing "USING")
        (Whitespace " ")
        (LParen "(")
        (Identifier "id")
        (RParen ")")))))"#
  );
}

#[test]
fn sqlite__natural_join__should_parse() {
  assert_tree!(
    SqliteDialect,
    "SELECT * FROM t1 NATURAL JOIN t2",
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
      (KeywordNatural "NATURAL")
      (Whitespace " ")
      (KeywordJoin "JOIN")
      (TableExpression
        (Whitespace " ")
        (Identifier "t2")))))"#
  );
}
