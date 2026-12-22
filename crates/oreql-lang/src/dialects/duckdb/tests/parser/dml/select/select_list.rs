use super::*;

#[test]
fn duckdb__select__exclude__multi_col__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT * EXCLUDE (id, name) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (SelectExceptClause
        (StarExpression
          (Whitespace " ")
          (Star "*"))
        (Whitespace " ")
        (KeywordExclude "EXCLUDE")
        (SelectExceptColumnList
          (Whitespace " ")
          (LParen "(")
          (Identifier "id")
          (Comma ",")
          (Whitespace " ")
          (Identifier "name")
          (RParen ")")))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

#[test]
fn duckdb__select__replace__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT * REPLACE (id + 1 AS id) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (SelectReplaceClause
        (StarExpression
          (Whitespace " ")
          (Star "*"))
        (Whitespace " ")
        (KeywordReplace "REPLACE")
        (Whitespace " ")
        (LParen "(")
        (AliasExpression
          (BinaryExpression
            (Identifier "id")
            (Operator
              (Whitespace " ")
              (Plus "+"))
            (NumberLiteral
              (Whitespace " ")
              (Number "1")))
          (Whitespace " ")
          (KeywordAs "AS")
          (Whitespace " ")
          (Identifier "id"))
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

#[test]
fn duckdb__select__columns__wildcard_qualified__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT t.* FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (QualifiedStarExpression
        (Whitespace " ")
        (Identifier "t")
        (Dot ".")
        (Star "*"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

#[test]
fn duckdb__select__replace__basic__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT * REPLACE (a * 2 AS a, b + 1 AS b) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (SelectReplaceClause
        (StarExpression
          (Whitespace " ")
          (Star "*"))
        (Whitespace " ")
        (KeywordReplace "REPLACE")
        (Whitespace " ")
        (LParen "(")
        (AliasExpression
          (BinaryExpression
            (Identifier "a")
            (Operator
              (Whitespace " ")
              (Star "*"))
            (NumberLiteral
              (Whitespace " ")
              (Number "2")))
          (Whitespace " ")
          (KeywordAs "AS")
          (Whitespace " ")
          (Identifier "a"))
        (Comma ",")
        (AliasExpression
          (BinaryExpression
            (Whitespace " ")
            (Identifier "b")
            (Operator
              (Whitespace " ")
              (Plus "+"))
            (NumberLiteral
              (Whitespace " ")
              (Number "1")))
          (Whitespace " ")
          (KeywordAs "AS")
          (Whitespace " ")
          (Identifier "b"))
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

/// DuckDB SELECT DISTINCT ON (col1, col2): returns one row per unique group
#[test]
fn duckdb__select__distinct_on__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT DISTINCT ON (dept) name, salary FROM t ORDER BY dept, salary DESC",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SetQuantifier
      (Whitespace " ")
      (KeywordDistinct "DISTINCT")
      (Whitespace " ")
      (KeywordOn "ON")
      (Whitespace " ")
      (LParen "(")
      (Identifier "dept")
      (RParen ")"))
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "name")
      (Comma ",")
      (Whitespace " ")
      (Identifier "salary")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t")))
  (OrderByClause
    (Whitespace " ")
    (KeywordOrderBy "ORDER BY")
    (OrderedExpression
      (Whitespace " ")
      (Identifier "dept"))
    (Comma ",")
    (OrderedExpression
      (Whitespace " ")
      (Identifier "salary")
      (OrderByQualifier
        (Whitespace " ")
        (KeywordDesc "DESC")))))"#
  );
}

/// DuckDB HISTOGRAM aggregate function
#[test]
fn duckdb__select__histogram_aggregate__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT HISTOGRAM(col) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (CallExpression
        (Whitespace " ")
        (Identifier "HISTOGRAM")
        (LParen "(")
        (Identifier "col")
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

/// DuckDB s.* EXCLUDE (col) struct star with exclude (SelectExceptClause with QualifiedStarExpression)
#[test]
fn duckdb__select__struct_star_exclude__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT s.* EXCLUDE (name) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (SelectExceptClause
        (QualifiedStarExpression
          (Whitespace " ")
          (Identifier "s")
          (Dot ".")
          (Star "*"))
        (Whitespace " ")
        (KeywordExclude "EXCLUDE")
        (SelectExceptColumnList
          (Whitespace " ")
          (LParen "(")
          (Identifier "name")
          (RParen ")")))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

/// DuckDB SELECT * EXCEPT (id) FROM t - star EXCEPT modifier (alias for EXCLUDE)
#[test]
fn duckdb__select__star_except__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT * EXCEPT (id) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (SelectExceptClause
        (StarExpression
          (Whitespace " ")
          (Star "*"))
        (Whitespace " ")
        (KeywordExcept "EXCEPT")
        (SelectExceptColumnList
          (Whitespace " ")
          (LParen "(")
          (Identifier "id")
          (RParen ")")))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

/// DuckDB `* RENAME (col AS new_col)` column rename modifier
#[test]
fn duckdb__star_rename__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT * RENAME (col AS new_col) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (SelectRenameClause
        (StarExpression
          (Whitespace " ")
          (Star "*"))
        (Whitespace " ")
        (KeywordRename "RENAME")
        (Whitespace " ")
        (LParen "(")
        (AliasExpression
          (Identifier "col")
          (Whitespace " ")
          (KeywordAs "AS")
          (Whitespace " ")
          (Identifier "new_col"))
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}
