use super::*;

#[test]
fn oracle__inner_join__should_parse() {
  assert_tree!(
    OracleDialect,
    "SELECT a FROM t INNER JOIN u ON t.id = u.id",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (Whitespace " ")
    (KeywordA "a"))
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
          (Identifier "u")))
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
            (Identifier "u")
            (Dot ".")
            (Identifier "id")))))))"#
  );
}

#[test]
fn oracle__left_join__should_parse() {
  assert_tree!(
    OracleDialect,
    "SELECT a FROM t LEFT JOIN u ON t.id = u.id",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (Whitespace " ")
    (KeywordA "a"))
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
          (Identifier "u")))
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
            (Identifier "u")
            (Dot ".")
            (Identifier "id")))))))"#
  );
}

#[test]
fn oracle__cross_join__should_parse() {
  assert_tree!(
    OracleDialect,
    "SELECT a FROM t CROSS JOIN u",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (Whitespace " ")
    (KeywordA "a"))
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
          (Identifier "u"))))))"#
  );
}
