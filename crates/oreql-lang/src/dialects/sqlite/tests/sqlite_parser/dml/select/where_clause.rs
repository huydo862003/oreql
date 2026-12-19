use super::*;

/// SELECT with WHERE filtering on equality
#[test]
fn sqlite__select_statement__with_equality_in_where__should_parse() {
  assert_tree!(
    SqliteDialect,
    "SELECT a FROM t WHERE a = 1",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (ColumnReference
      (Whitespace " ")
      (Identifier "a")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (TableReference
        (Whitespace " ")
        (Identifier "t"))))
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

/// SELECT with WHERE using AND to combine conditions
#[test]
fn sqlite__select_statement__with_and_condition_in_where__should_parse() {
  assert_tree!(
    SqliteDialect,
    "SELECT a FROM t WHERE a = 1 AND b = 2",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (ColumnReference
      (Whitespace " ")
      (Identifier "a")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (TableReference
        (Whitespace " ")
        (Identifier "t"))))
  (WhereClause
    (Whitespace " ")
    (KeywordWhere "WHERE")
    (BinaryExpression
      (BinaryExpression
        (Whitespace " ")
        (Identifier "a")
        (Operator
          (Whitespace " ")
          (Eq "="))
        (NumberLiteral
          (Whitespace " ")
          (Number "1")))
      (Operator
        (Whitespace " ")
        (KeywordAnd "AND"))
      (BinaryExpression
        (Whitespace " ")
        (Identifier "b")
        (Operator
          (Whitespace " ")
          (Eq "="))
        (NumberLiteral
          (Whitespace " ")
          (Number "2"))))))"#
  );
}

/// SELECT with WHERE using COLLATE for locale-aware comparison
#[test]
fn sqlite__select_statement__with_collate_in_where__should_parse() {
  assert_tree!(
    SqliteDialect,
    "SELECT * FROM data WHERE item = 'value_1' COLLATE NOCASE ORDER BY item ASC LIMIT 1 OFFSET 0",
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
        (KeywordData "data"))))
  (WhereClause
    (Whitespace " ")
    (KeywordWhere "WHERE")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "item")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (BinaryExpression
        (StringLiteral
          (Whitespace " ")
          (String "'value_1'"))
        (Operator
          (Whitespace " ")
          (KeywordCollate "COLLATE"))
        (Whitespace " ")
        (Identifier "NOCASE"))))
  (OrderByClause
    (Whitespace " ")
    (KeywordOrderBy "ORDER BY")
    (OrderedExpression
      (Whitespace " ")
      (Identifier "item")
      (OrderByQualifier
        (Whitespace " ")
        (KeywordAsc "ASC"))))
  (LimitClause
    (Whitespace " ")
    (KeywordLimit "LIMIT")
    (NumberLiteral
      (Whitespace " ")
      (Number "1")))
  (OffsetClause
    (Whitespace " ")
    (KeywordOffset "OFFSET")
    (NumberLiteral
      (Whitespace " ")
      (Number "0"))))"#
  );
}

/// SELECT with WHERE clause filtering rows
#[test]
fn sqlite__select_with_where() {
  assert_tree!(
    SqliteDialect,
    "SELECT a FROM t WHERE a > 1",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (ColumnReference
      (Whitespace " ")
      (Identifier "a")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (TableReference
        (Whitespace " ")
        (Identifier "t"))))
  (WhereClause
    (Whitespace " ")
    (KeywordWhere "WHERE")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "a")
      (Operator
        (Whitespace " ")
        (Gt ">"))
      (NumberLiteral
        (Whitespace " ")
        (Number "1")))))"#
  );
}
