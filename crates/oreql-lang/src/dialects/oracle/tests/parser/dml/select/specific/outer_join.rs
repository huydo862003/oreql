use super::*;

/// Oracle (+) outer join operator
#[test]
fn oracle__select__outer_join_plus__should_parse() {
  assert_tree!(
    OracleDialect,
    "SELECT * FROM a, b WHERE a.id = b.id(+)",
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
    (TableExpression
      (Whitespace " ")
      (KeywordA "a"))
    (Comma ",")
    (TableExpression
      (Whitespace " ")
      (Identifier "b")))
  (WhereClause
    (Whitespace " ")
    (KeywordWhere "WHERE")
    (BinaryExpression
      (DotExpression
        (Whitespace " ")
        (KeywordA "a")
        (Dot ".")
        (Identifier "id"))
      (Operator
        (Whitespace " ")
        (Eq "="))
      (UnaryExpression
        (DotExpression
          (Whitespace " ")
          (Identifier "b")
          (Dot ".")
          (Identifier "id"))
        (OuterJoinPlus "(+)")))))"#
  );
}

#[test]
fn oracle__select__outer_join_right__should_parse() {
  assert_tree!(
    OracleDialect,
    "SELECT * FROM t, s WHERE t.id = s.id(+)",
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
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))
    (Comma ",")
    (TableExpression
      (Whitespace " ")
      (Identifier "s")))
  (WhereClause
    (Whitespace " ")
    (KeywordWhere "WHERE")
    (BinaryExpression
      (DotExpression
        (Whitespace " ")
        (Identifier "t")
        (Dot ".")
        (Identifier "id"))
      (Operator
        (Whitespace " ")
        (Eq "="))
      (UnaryExpression
        (DotExpression
          (Whitespace " ")
          (Identifier "s")
          (Dot ".")
          (Identifier "id"))
        (OuterJoinPlus "(+)")))))"#
  );
}

#[test]
fn oracle__select__outer_join_both__should_parse() {
  assert_tree!(
    OracleDialect,
    "SELECT * FROM t, s WHERE t.a(+) = s.a",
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
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))
    (Comma ",")
    (TableExpression
      (Whitespace " ")
      (Identifier "s")))
  (WhereClause
    (Whitespace " ")
    (KeywordWhere "WHERE")
    (BinaryExpression
      (UnaryExpression
        (DotExpression
          (Whitespace " ")
          (Identifier "t")
          (Dot ".")
          (KeywordA "a"))
        (OuterJoinPlus "(+)"))
      (Operator
        (Whitespace " ")
        (Eq "="))
      (DotExpression
        (Whitespace " ")
        (Identifier "s")
        (Dot ".")
        (KeywordA "a")))))"#
  );
}

/// Oracle `t1 LEFT OUTER JOIN t2 PARTITION BY (col) ON t1.id = t2.id`: partition outer join
#[test]
fn oracle__select__partition_outer_join__should_parse() {
  assert_tree!(
    OracleDialect,
    "SELECT * FROM t1 LEFT OUTER JOIN t2 PARTITION BY (col) ON t1.id = t2.id",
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
        (PartitionByClause
          (Whitespace " ")
          (Identifier "t2")
          (Whitespace " ")
          (KeywordPartitionBy "PARTITION BY")
          (Whitespace " ")
          (LParen "(")
          (Identifier "col")
          (RParen ")")))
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
