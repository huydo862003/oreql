use super::*;

#[test]
fn oracle__subquery__scalar__should_parse() {
  assert_tree!(
    OracleDialect,
    "SELECT (SELECT max(a) FROM u) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SubqueryExpression
      (Whitespace " ")
      (LParen "(")
      (SelectStatement
        (SelectClause
          (KeywordSelect "SELECT")
          (CallExpression
            (Whitespace " ")
            (Identifier "max")
            (LParen "(")
            (KeywordA "a")
            (RParen ")")))
        (FromClause
          (Whitespace " ")
          (KeywordFrom "FROM")
          (TableExpression
            (TableReference
              (Whitespace " ")
              (Identifier "u")))))
      (RParen ")")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (TableReference
        (Whitespace " ")
        (Identifier "t")))))"#
  );
}
