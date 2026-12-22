use super::*;

/// INSERT INTO ... SELECT
#[test]
fn base__insert__with_select__should_parse() {
  assert_tree!(
    "INSERT INTO users (id) SELECT id FROM temp_users",
    r#"(InsertStatement
  (KeywordInsert "INSERT")
  (IntoClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (Whitespace " ")
    (Identifier "users")
    (Whitespace " ")
    (LParen "(")
    (Identifier "id")
    (RParen ")"))
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (Whitespace " ")
        (Identifier "id")))
    (FromClause
      (Whitespace " ")
      (KeywordFrom "FROM")
      (TableExpression
        (Whitespace " ")
        (Identifier "temp_users")))))"#
  );
}

#[test]
fn base__insert__select_other__should_parse() {
  assert_tree!(
    "INSERT INTO archive SELECT * FROM orders WHERE year < 2020",
    r#"(InsertStatement
  (KeywordInsert "INSERT")
  (IntoClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (Whitespace " ")
    (Identifier "archive"))
  (SelectStatement
    (SelectClause
      (Whitespace " ")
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
        (Identifier "orders")))
    (WhereClause
      (Whitespace " ")
      (KeywordWhere "WHERE")
      (BinaryExpression
        (Whitespace " ")
        (Identifier "year")
        (Operator
          (Whitespace " ")
          (Lt "<"))
        (NumberLiteral
          (Whitespace " ")
          (Number "2020"))))))"#
  );
}

#[test]
fn base__insert__select_columns__should_parse() {
  assert_tree!(
    "INSERT INTO summary (id, total) SELECT id, SUM(amount) FROM sales GROUP BY id",
    r#"(InsertStatement
  (KeywordInsert "INSERT")
  (IntoClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (Whitespace " ")
    (Identifier "summary")
    (Whitespace " ")
    (LParen "(")
    (Identifier "id")
    (Comma ",")
    (Whitespace " ")
    (Identifier "total")
    (RParen ")"))
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (Whitespace " ")
        (Identifier "id")
        (Comma ",")
        (CallExpression
          (Whitespace " ")
          (Identifier "SUM")
          (LParen "(")
          (Identifier "amount")
          (RParen ")"))))
    (FromClause
      (Whitespace " ")
      (KeywordFrom "FROM")
      (TableExpression
        (Whitespace " ")
        (Identifier "sales")))
    (GroupByClause
      (Whitespace " ")
      (KeywordGroupBy "GROUP BY")
      (Whitespace " ")
      (Identifier "id"))))"#
  );
}
