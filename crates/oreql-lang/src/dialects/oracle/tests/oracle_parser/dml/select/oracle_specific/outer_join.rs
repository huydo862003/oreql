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
    (StarExpression
      (Whitespace " ")
      (Star "*")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (TableReference
        (Whitespace " ")
        (KeywordA "a")))
    (Comma ",")
    (TableExpression
      (TableReference
        (Whitespace " ")
        (Identifier "b"))))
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
