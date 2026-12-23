use super::*;

#[test]
fn redshift__join__inner__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "SELECT * FROM t1 INNER JOIN t2 ON t1.id = t2.id",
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
            (Identifier "id")))))))"#
  );
}

#[test]
fn redshift__join__left__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "SELECT * FROM t1 LEFT JOIN t2 ON t1.id = t2.id",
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
            (Identifier "id")))))))"#
  );
}

#[test]
fn redshift__join__left_outer__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "SELECT * FROM t1 LEFT OUTER JOIN t2 ON t1.id = t2.id",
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
      (KeywordLeft "LEFT")
      (Whitespace " ")
      (KeywordOuter "OUTER")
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
            (Identifier "id")))))))"#
  );
}

#[test]
fn redshift__join__right__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "SELECT * FROM t1 RIGHT JOIN t2 ON t1.id = t2.id",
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
      (KeywordRight "RIGHT")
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
            (Identifier "id")))))))"#
  );
}

#[test]
fn redshift__join__right_outer__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "SELECT * FROM t1 RIGHT OUTER JOIN t2 ON t1.id = t2.id",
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
      (KeywordRight "RIGHT")
      (Whitespace " ")
      (KeywordOuter "OUTER")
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
            (Identifier "id")))))))"#
  );
}

#[test]
fn redshift__join__full_outer__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "SELECT * FROM t1 FULL OUTER JOIN t2 ON t1.id = t2.id",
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
      (KeywordFull "FULL")
      (Whitespace " ")
      (KeywordOuter "OUTER")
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
            (Identifier "id")))))))"#
  );
}

#[test]
fn redshift__join__full_outer_explicit__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "SELECT * FROM t1 FULL JOIN t2 ON t1.id = t2.id",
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
      (KeywordFull "FULL")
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
            (Identifier "id")))))))"#
  );
}
