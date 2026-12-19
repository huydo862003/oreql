use super::*;

/// WHERE with equality condition
#[test]
fn postgres__select__where_equality__should_parse() {
  assert_tree!(
    PostgresDialect,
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

/// WHERE with IS NULL
#[test]
fn postgres__select__where_is_null__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SELECT a FROM t WHERE a IS NULL",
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
    (IsExpression
      (Whitespace " ")
      (Identifier "a")
      (Whitespace " ")
      (KeywordIs "IS")
      (NullLiteral
        (Whitespace " ")
        (KeywordNull "NULL")))))"#
  );
}

/// WHERE with BETWEEN
#[test]
fn postgres__select__where_between__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SELECT a FROM t WHERE a BETWEEN 1 AND 10",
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
    (BetweenExpression
      (Whitespace " ")
      (Identifier "a")
      (Whitespace " ")
      (KeywordBetween "BETWEEN")
      (NumberLiteral
        (Whitespace " ")
        (Number "1"))
      (Whitespace " ")
      (KeywordAnd "AND")
      (NumberLiteral
        (Whitespace " ")
        (Number "10")))))"#
  );
}

/// WHERE with IN list
#[test]
fn postgres__select__where_in__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SELECT a FROM t WHERE a IN (1, 2, 3)",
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
    (InExpression
      (Whitespace " ")
      (Identifier "a")
      (Whitespace " ")
      (KeywordIn "IN")
      (Whitespace " ")
      (LParen "(")
      (NumberLiteral
        (Number "1"))
      (Comma ",")
      (NumberLiteral
        (Whitespace " ")
        (Number "2"))
      (Comma ",")
      (NumberLiteral
        (Whitespace " ")
        (Number "3"))
      (RParen ")"))))"#
  );
}

/// WHERE with LIKE
#[test]
fn postgres__select__where_like__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SELECT a FROM t WHERE a LIKE '%foo%'",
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
    (LikeExpression
      (Whitespace " ")
      (Identifier "a")
      (Whitespace " ")
      (KeywordLike "LIKE")
      (StringLiteral
        (Whitespace " ")
        (String "'%foo%'")))))"#
  );
}

/// WHERE with NOT
#[test]
fn postgres__select__where_not__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SELECT a FROM t WHERE NOT a = 1",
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
    (UnaryExpression
      (Operator
        (Whitespace " ")
        (KeywordNot "NOT"))
      (BinaryExpression
        (Whitespace " ")
        (Identifier "a")
        (Operator
          (Whitespace " ")
          (Eq "="))
        (NumberLiteral
          (Whitespace " ")
          (Number "1"))))))"#
  );
}

/// SELECT with WHERE clause
#[test]
fn postgres__select__with_where__should_parse() {
  assert_tree!(
    PostgresDialect,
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
