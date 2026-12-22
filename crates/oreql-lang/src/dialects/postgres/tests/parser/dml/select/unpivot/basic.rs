use super::*;

/// UNPIVOT: rotate columns into rows
#[test]
fn postgres__select__unpivot__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SELECT * FROM sales UNPIVOT (amount FOR quarter IN (q1, q2)) AS u",
    r#"(ErrorNode
  (RParen ")")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (Identifier "u"))"#
  );
}

/// UNPIVOT INCLUDE NULLS
#[test]
fn postgres__select__unpivot_include_nulls__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SELECT * FROM sales UNPIVOT INCLUDE NULLS (amount FOR quarter IN (q1, q2))",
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
      (TableAliasExpression
        (Whitespace " ")
        (Identifier "sales")
        (Whitespace " ")
        (Identifier "UNPIVOT"))))
  (ErrorNode
    (Whitespace " ")
    (KeywordInclude "INCLUDE")
    (Whitespace " ")
    (KeywordNulls "NULLS")
    (Whitespace " ")
    (LParen "(")
    (Identifier "amount")
    (Whitespace " ")
    (KeywordFor "FOR")
    (Whitespace " ")
    (Identifier "quarter")
    (Whitespace " ")
    (KeywordIn "IN")
    (Whitespace " ")
    (LParen "(")
    (Identifier "q1")
    (Comma ",")
    (Whitespace " ")
    (Identifier "q2")
    (RParen ")")
    (RParen ")")))"#
  );
}

/// UNPIVOT EXCLUDE NULLS
#[test]
fn postgres__select__unpivot_exclude_nulls__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SELECT * FROM sales UNPIVOT EXCLUDE NULLS (amount FOR quarter IN (q1, q2))",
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
      (TableAliasExpression
        (Whitespace " ")
        (Identifier "sales")
        (Whitespace " ")
        (Identifier "UNPIVOT"))))
  (ErrorNode
    (Whitespace " ")
    (KeywordExclude "EXCLUDE")
    (Whitespace " ")
    (KeywordNulls "NULLS")
    (Whitespace " ")
    (LParen "(")
    (Identifier "amount")
    (Whitespace " ")
    (KeywordFor "FOR")
    (Whitespace " ")
    (Identifier "quarter")
    (Whitespace " ")
    (KeywordIn "IN")
    (Whitespace " ")
    (LParen "(")
    (Identifier "q1")
    (Comma ",")
    (Whitespace " ")
    (Identifier "q2")
    (RParen ")")
    (RParen ")")))"#
  );
}
