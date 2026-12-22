use super::*;

/// DuckDB prefix alias syntax: `FROM alias: table SELECT col`
/// The alias comes before the table name, separated by a colon
#[test]
fn duckdb__select__from_prefix_alias__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "FROM alias: t SELECT col",
    r#"(SelectStatement
  (FromClause
    (KeywordFrom "FROM")
    (TableExpression
      (TableAliasExpression
        (Whitespace " ")
        (Identifier "alias")
        (Colon ":")
        (Whitespace " ")
        (Identifier "t"))))
  (SelectClause
    (Whitespace " ")
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "col"))))"#
  );
}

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

/// DuckDB FROM-first query syntax (FROM clause precedes SELECT)
#[test]
fn duckdb__select__from_first__select_ab__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "FROM t SELECT a, b",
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
      (Identifier "a")
      (Comma ",")
      (Whitespace " ")
      (Identifier "b"))))"#
  );
}

/// DuckDB FROM range(n) table function (without SELECT keyword) - FROM-first syntax
#[test]
fn duckdb__select__from_first__range_table_fn__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "FROM range(3)",
    r#"(SelectStatement
  (FromClause
    (KeywordFrom "FROM")
    (TableExpression
      (CallExpression
        (Whitespace " ")
        (KeywordRange "range")
        (LParen "(")
        (NumberLiteral
          (Number "3"))
        (RParen ")")))))"#
  );
}
