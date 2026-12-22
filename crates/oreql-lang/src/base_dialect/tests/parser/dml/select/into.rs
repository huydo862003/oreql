use super::*;

/// SELECT INTO - ISO SQL bulk insert into new table
#[test]
fn base__select__into_table__should_parse() {
  assert_tree!(
    "SELECT a, b INTO new_table FROM src",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "a")
      (Comma ",")
      (Whitespace " ")
      (Identifier "b")))
  (IntoClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (TableExpression
      (Whitespace " ")
      (Identifier "new_table")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "src"))))"#
  );
}

/// SELECT INTO TEMPORARY TABLE: create a temp table from a query
#[test]
fn base__select__into_temporary_table__should_parse() {
  assert_tree!(
    "SELECT * INTO TEMPORARY TABLE tmp FROM src",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (StarExpression
        (Whitespace " ")
        (Star "*"))))
  (IntoClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (Whitespace " ")
    (KeywordTemporary "TEMPORARY")
    (Whitespace " ")
    (KeywordTable "TABLE")
    (TableExpression
      (Whitespace " ")
      (Identifier "tmp")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "src"))))"#
  );
}

#[test]
fn base__select__into_other__should_parse() {
  assert_tree!(
    "SELECT id, name INTO backup_users FROM users WHERE active = 1",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "id")
      (Comma ",")
      (Whitespace " ")
      (Identifier "name")))
  (IntoClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (TableExpression
      (Whitespace " ")
      (Identifier "backup_users")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "users")))
  (WhereClause
    (Whitespace " ")
    (KeywordWhere "WHERE")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "active")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (NumberLiteral
        (Whitespace " ")
        (Number "1")))))"#
  );
}
