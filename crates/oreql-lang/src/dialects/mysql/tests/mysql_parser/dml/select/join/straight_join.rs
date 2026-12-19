use super::*;

#[test]
fn mysql__select__straight_join__should_parse() {
  assert_tree!(
    MysqlDialect,
    "SELECT * FROM t1 STRAIGHT_JOIN t2 ON t1.id = t2.id",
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
          (Identifier "t1")))
      (Whitespace " ")
      (KeywordStraightJoin "STRAIGHT_JOIN")
      (TableExpression
        (TableReference
          (Whitespace " ")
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
