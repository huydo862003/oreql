use super::*;

/// Standalone VALUES query with multiple rows
#[test]
fn base__select__values_query__should_parse() {
  assert_tree!(
    "VALUES (1, 'a'), (2, 'b')",
    r#"(SelectStatement
  (ValuesClause
    (KeywordValues "VALUES")
    (TupleExpression
      (Whitespace " ")
      (LParen "(")
      (NumberLiteral
        (Number "1"))
      (Comma ",")
      (StringLiteral
        (Whitespace " ")
        (String "'a'"))
      (RParen ")"))
    (Comma ",")
    (TupleExpression
      (Whitespace " ")
      (LParen "(")
      (NumberLiteral
        (Number "2"))
      (Comma ",")
      (StringLiteral
        (Whitespace " ")
        (String "'b'"))
      (RParen ")"))))"#
  );
}

/// VALUES query with ORDER BY and LIMIT (single-value rows parse as ParenExpression)
#[test]
fn base__select__values_query_with_order_limit__should_parse() {
  assert_tree!(
    "VALUES (1), (2), (3) ORDER BY 1 LIMIT 2",
    r#"(SelectStatement
  (ValuesClause
    (KeywordValues "VALUES")
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (NumberLiteral
        (Number "1"))
      (RParen ")"))
    (Comma ",")
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (NumberLiteral
        (Number "2"))
      (RParen ")"))
    (Comma ",")
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (NumberLiteral
        (Number "3"))
      (RParen ")")))
  (OrderByClause
    (Whitespace " ")
    (KeywordOrderBy "ORDER BY")
    (OrderedExpression
      (NumberLiteral
        (Whitespace " ")
        (Number "1"))))
  (LimitClause
    (Whitespace " ")
    (KeywordLimit "LIMIT")
    (NumberLiteral
      (Whitespace " ")
      (Number "2"))))"#
  );
}

/// TABLE t - ISO SQL F661 simple table shorthand (equivalent to SELECT * FROM t)
#[test]
fn base__select__table_query__should_parse() {
  assert_tree!(
    "TABLE employees",
    r#"(TableStatement
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "employees"))"#
  );
}

/// TABLE t ORDER BY col LIMIT 10 - ISO SQL F661 with trailing clauses
#[test]
fn base__select__table_query_with_clauses__should_parse() {
  assert_tree!(
    "TABLE employees ORDER BY id LIMIT 10",
    r#"(TableStatement
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "employees")
  (OrderByClause
    (Whitespace " ")
    (KeywordOrderBy "ORDER BY")
    (OrderedExpression
      (Whitespace " ")
      (Identifier "id")))
  (LimitClause
    (Whitespace " ")
    (KeywordLimit "LIMIT")
    (NumberLiteral
      (Whitespace " ")
      (Number "10"))))"#
  );
}
