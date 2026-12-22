use super::*;

#[test]
fn duckdb__select__columns_star__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT COLUMNS(*) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (CallExpression
        (Whitespace " ")
        (KeywordColumns "COLUMNS")
        (LParen "(")
        (StarExpression
          (Star "*"))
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
fn duckdb__select__columns_regex__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT COLUMNS('col_.*') FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (CallExpression
        (Whitespace " ")
        (KeywordColumns "COLUMNS")
        (LParen "(")
        (StringLiteral
          (String "'col_.*'"))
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
fn duckdb__select__columns_exclude__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT * EXCLUDE (id) FROM t",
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
fn duckdb__select__columns_replace__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT * REPLACE (id * 2 AS id) FROM t",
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
              (Star "*"))
            (NumberLiteral
              (Whitespace " ")
              (Number "2")))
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
fn duckdb__select__columns_exclude_and_replace__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT * EXCLUDE (created_at) REPLACE (id * 2 AS id) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (SelectReplaceClause
        (SelectExceptClause
          (StarExpression
            (Whitespace " ")
            (Star "*"))
          (Whitespace " ")
          (KeywordExclude "EXCLUDE")
          (SelectExceptColumnList
            (Whitespace " ")
            (LParen "(")
            (Identifier "created_at")
            (RParen ")")))
        (Whitespace " ")
        (KeywordReplace "REPLACE")
        (Whitespace " ")
        (LParen "(")
        (AliasExpression
          (BinaryExpression
            (Identifier "id")
            (Operator
              (Whitespace " ")
              (Star "*"))
            (NumberLiteral
              (Whitespace " ")
              (Number "2")))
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

/// DuckDB COLUMNS(['col1','col2']) explicit column list (ArrayExpression inside COLUMNS call)
#[test]
fn duckdb__select__columns_list__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT COLUMNS(['a', 'b']) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (CallExpression
        (Whitespace " ")
        (KeywordColumns "COLUMNS")
        (LParen "(")
        (ArrayExpression
          (LBracket "[")
          (StringLiteral
            (String "'a'"))
          (Comma ",")
          (StringLiteral
            (Whitespace " ")
            (String "'b'"))
          (RBracket "]"))
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

/// DuckDB COLUMNS(lambda c: condition) lambda column filter (LambdaExpression inside COLUMNS)
#[test]
fn duckdb__select__columns_lambda__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT COLUMNS(c -> c LIKE '%num%') FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (CallExpression
        (Whitespace " ")
        (KeywordColumns "COLUMNS")
        (LParen "(")
        (LambdaExpression
          (Identifier "c")
          (Whitespace " ")
          (Arrow "->")
          (LikeExpression
            (Whitespace " ")
            (Identifier "c")
            (Whitespace " ")
            (KeywordLike "LIKE")
            (StringLiteral
              (Whitespace " ")
              (String "'%num%'"))))
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

/// DuckDB min(COLUMNS(*)) aggregate applied to column expansion
#[test]
fn duckdb__select__columns_aggregate__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT min(COLUMNS(*)) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (CallExpression
        (Whitespace " ")
        (Identifier "min")
        (LParen "(")
        (CallExpression
          (KeywordColumns "COLUMNS")
          (LParen "(")
          (StarExpression
            (Star "*"))
          (RParen ")"))
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

/// DuckDB COLUMNS(*) + COLUMNS(*) column-wise arithmetic (infix expression)
#[test]
fn duckdb__columns__arithmetic__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT COLUMNS(*) + COLUMNS(*) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (BinaryExpression
        (CallExpression
          (Whitespace " ")
          (KeywordColumns "COLUMNS")
          (LParen "(")
          (StarExpression
            (Star "*"))
          (RParen ")"))
        (Operator
          (Whitespace " ")
          (Plus "+"))
        (CallExpression
          (Whitespace " ")
          (KeywordColumns "COLUMNS")
          (LParen "(")
          (StarExpression
            (Star "*"))
          (RParen ")")))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

/// DuckDB UNPACK(COLUMNS([...])): wrapping COLUMNS in UNPACK works as CallExpression
#[test]
fn duckdb__select__unpack_columns__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT UNPACK(COLUMNS(['a', 'b'])) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (CallExpression
        (Whitespace " ")
        (Identifier "UNPACK")
        (LParen "(")
        (CallExpression
          (KeywordColumns "COLUMNS")
          (LParen "(")
          (ArrayExpression
            (LBracket "[")
            (StringLiteral
              (String "'a'"))
            (Comma ",")
            (StringLiteral
              (Whitespace " ")
              (String "'b'"))
            (RBracket "]"))
          (RParen ")"))
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

/// DuckDB `*COLUMNS(*)` Python-style unpack operator inside a function call argument
#[test]
fn duckdb__select__star_columns__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT fn(*COLUMNS(*)) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (CallExpression
        (Whitespace " ")
        (Identifier "fn")
        (LParen "(")
        (UnaryExpression
          (Operator
            (Star "*"))
          (CallExpression
            (KeywordColumns "COLUMNS")
            (LParen "(")
            (StarExpression
              (Star "*"))
            (RParen ")")))
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}
