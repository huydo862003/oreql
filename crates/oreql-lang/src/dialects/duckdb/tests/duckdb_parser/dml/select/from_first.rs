use super::*;

#[test]
fn duckdb__select__from_first__basic__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "FROM t SELECT id, name",
    r#"(SelectStatement
  (FromClause
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t")))
  (SelectClause
    (Whitespace " ")
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "id")
      (Comma ",")
      (Whitespace " ")
      (Identifier "name"))))"#
  );
}

#[test]
fn duckdb__select__from_first__star__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "FROM t SELECT *",
    r#"(SelectStatement
  (FromClause
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t")))
  (SelectClause
    (Whitespace " ")
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (StarExpression
        (Whitespace " ")
        (Star "*")))))"#
  );
}

#[test]
fn duckdb__select__from_first__with_where__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "FROM t SELECT id WHERE id > 10",
    r#"(SelectStatement
  (FromClause
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t")))
  (SelectClause
    (Whitespace " ")
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "id")))
  (WhereClause
    (Whitespace " ")
    (KeywordWhere "WHERE")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "id")
      (Operator
        (Whitespace " ")
        (Gt ">"))
      (NumberLiteral
        (Whitespace " ")
        (Number "10")))))"#
  );
}

#[test]
fn duckdb__select__from_first__select_star_shorthand__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "FROM t",
    r#"(SelectStatement
  (FromClause
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

#[test]
fn duckdb__select__from_first__with_join__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "FROM t JOIN other ON t.id = other.t_id SELECT t.id, other.name",
    r#"(SelectStatement
  (FromClause
    (KeywordFrom "FROM")
    (JoinExpression
      (TableExpression
        (Whitespace " ")
        (Identifier "t"))
      (Whitespace " ")
      (KeywordJoin "JOIN")
      (TableExpression
        (Whitespace " ")
        (Identifier "other"))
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
            (Identifier "other")
            (Dot ".")
            (Identifier "t_id"))))))
  (SelectClause
    (Whitespace " ")
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (DotExpression
        (Whitespace " ")
        (Identifier "t")
        (Dot ".")
        (Identifier "id"))
      (Comma ",")
      (DotExpression
        (Whitespace " ")
        (Identifier "other")
        (Dot ".")
        (Identifier "name")))))"#
  );
}
