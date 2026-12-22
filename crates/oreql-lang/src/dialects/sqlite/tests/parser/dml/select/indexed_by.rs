use super::*;

/// SELECT with INDEXED BY hints the query planner to use a specific index
#[test]
fn sqlite__select__indexed_by__should_parse() {
  assert_tree!(
    SqliteDialect,
    "SELECT a FROM t INDEXED BY idx WHERE a = 1",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "a")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t")))
  (Whitespace " ")
  (KeywordIndexedBy "INDEXED BY")
  (Whitespace " ")
  (Identifier "idx")
  (WhereClause
    (Whitespace " ")
    (KeywordWhere "WHERE")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "a")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (NumberLiteral
        (Whitespace " ")
        (Number "1")))))"#
  );
}

/* NOT INDEXED */

/// SELECT with NOT INDEXED prevents the query planner from using any index
#[test]
fn sqlite__select__not_indexed__should_parse() {
  assert_tree!(
    SqliteDialect,
    "SELECT * FROM t NOT INDEXED",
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
      (Identifier "t")))
  (Whitespace " ")
  (KeywordNotIndexed "NOT INDEXED"))"#
  );
}

#[test]
fn sqlite__select__indexed_by_in_join__should_parse() {
  assert_tree!(
    SqliteDialect,
    "SELECT * FROM t INDEXED BY idx1 JOIN s ON t.id = s.id",
    r#"(ErrorNode
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (Identifier "t")
  (Dot ".")
  (Identifier "id")
  (Whitespace " ")
  (Eq "=")
  (Whitespace " ")
  (Identifier "s")
  (Dot ".")
  (Identifier "id"))"#
  );
}
