use super::*;

/// DuckDB UNNEST with WITH ORDINALITY adds a row number column
#[test]
fn duckdb__select__unnest_with_ordinality__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT * FROM UNNEST(arr) WITH ORDINALITY AS t(val, pos)",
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
        (TableOrdinalityExpression
          (UnnestExpression
            (Whitespace " ")
            (KeywordUnnest "UNNEST")
            (LParen "(")
            (Identifier "arr")
            (RParen ")"))
          (Whitespace " ")
          (KeywordWith "WITH")
          (Whitespace " ")
          (KeywordOrdinality "ORDINALITY"))
        (Whitespace " ")
        (KeywordAs "AS")
        (Whitespace " ")
        (Identifier "t")
        (LParen "(")
        (Identifier "val")
        (Comma ",")
        (Whitespace " ")
        (Identifier "pos")
        (RParen ")")))))"#
  );
}

/// DuckDB glob table function in FROM clause (glob is a keyword but can be a table function)
#[test]
fn duckdb__select__glob_table_function__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT * FROM glob('path/*.csv')",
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
      (CallExpression
        (Whitespace " ")
        (KeywordGlob "glob")
        (LParen "(")
        (StringLiteral
          (String "'path/*.csv'"))
        (RParen ")")))))"#
  );
}
/// DuckDB `SELECT * FROM read_csv('file.csv')` - table function for reading CSV files
#[test]
fn duckdb__read_csv_table_function__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT * FROM read_csv('file.csv')",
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
      (CallExpression
        (Whitespace " ")
        (Identifier "read_csv")
        (LParen "(")
        (StringLiteral
          (String "'file.csv'"))
        (RParen ")")))))"#
  );
}

/// DuckDB list slicing (lst[1:3]) and struct literal ({'a': 1, 'b': 2})
#[test]
fn duckdb__select__list_slice_and_struct_literal__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT lst[1:3], {'a': 1, 'b': 2}",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (SubscriptExpression
        (Whitespace " ")
        (Identifier "lst")
        (LBracket "[")
        (NumberLiteral
          (Number "1"))
        (Colon ":")
        (NumberLiteral
          (Number "3"))
        (RBracket "]"))
      (Comma ",")
      (StructExpression
        (Whitespace " ")
        (LBrace "{")
        (StringLiteral
          (String "'a'"))
        (Colon ":")
        (NumberLiteral
          (Whitespace " ")
          (Number "1"))
        (Comma ",")
        (StringLiteral
          (Whitespace " ")
          (String "'b'"))
        (Colon ":")
        (NumberLiteral
          (Whitespace " ")
          (Number "2"))
        (RBrace "}")))))"#
  );
}

/// DuckDB unnest(s) expands struct/list to columns/rows
#[test]
fn duckdb__select__unnest__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT unnest(s), unnest({'a': 1})",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (CallExpression
        (Whitespace " ")
        (KeywordUnnest "unnest")
        (LParen "(")
        (Identifier "s")
        (RParen ")"))
      (Comma ",")
      (CallExpression
        (Whitespace " ")
        (KeywordUnnest "unnest")
        (LParen "(")
        (StructExpression
          (LBrace "{")
          (StringLiteral
            (String "'a'"))
          (Colon ":")
          (NumberLiteral
            (Whitespace " ")
            (Number "1"))
          (RBrace "}"))
        (RParen ")")))))"#
  );
}

/// DuckDB lambda in list_transform, TRY_CAST, and IF expressions
#[test]
fn duckdb__select__lambda_trycaset_if__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT list_transform(lst, x -> x + 1), TRY_CAST(a AS INT), IF(a > 0, 1, 0)",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (CallExpression
        (Whitespace " ")
        (Identifier "list_transform")
        (LParen "(")
        (Identifier "lst")
        (Comma ",")
        (LambdaExpression
          (Whitespace " ")
          (Identifier "x")
          (Whitespace " ")
          (Arrow "->")
          (BinaryExpression
            (Whitespace " ")
            (Identifier "x")
            (Operator
              (Whitespace " ")
              (Plus "+"))
            (NumberLiteral
              (Whitespace " ")
              (Number "1"))))
        (RParen ")"))
      (Comma ",")
      (CallExpression
        (Whitespace " ")
        (KeywordTryCast "TRY_CAST")
        (LParen "(")
        (CastArgumentSpecialForm
          (Identifier "a")
          (Whitespace " ")
          (KeywordAs "AS")
          (DataType
            (Whitespace " ")
            (KeywordInt "INT")))
        (RParen ")"))
      (Comma ",")
      (CallExpression
        (Whitespace " ")
        (KeywordIf "IF")
        (LParen "(")
        (BinaryExpression
          (Identifier "a")
          (Operator
            (Whitespace " ")
            (Gt ">"))
          (NumberLiteral
            (Whitespace " ")
            (Number "0")))
        (Comma ",")
        (NumberLiteral
          (Whitespace " ")
          (Number "1"))
        (Comma ",")
        (NumberLiteral
          (Whitespace " ")
          (Number "0"))
        (RParen ")")))))"#
  );
}

/// DuckDB COLLATE operator for locale-specific string comparison
#[test]
fn duckdb__select__collate__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT name COLLATE NOCASE FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (BinaryExpression
        (Whitespace " ")
        (Identifier "name")
        (Operator
          (Whitespace " ")
          (KeywordCollate "COLLATE"))
        (Whitespace " ")
        (Identifier "NOCASE"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

/// DuckDB SELECT * FROM ATTACHED_DB.schema.t - multi-part attached database reference
#[test]
fn duckdb__select__attached_db_reference__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT * FROM ATTACHED_DB.schema.t",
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
      (DotExpression
        (Whitespace " ")
        (Identifier "ATTACHED_DB")
        (Dot ".")
        (KeywordSchema "schema")
        (Dot ".")
        (Identifier "t")))))"#
  );
}

/// DuckDB `#1` column ordinal reference in ORDER BY
#[test]
fn duckdb__select__order_by_hash_ordinal__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT a FROM t ORDER BY #1",
    r##"(SelectStatement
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
  (OrderByClause
    (Whitespace " ")
    (KeywordOrderBy "ORDER BY")
    (OrderedExpression
      (DuckdbHashOrdinalExpression
        (Whitespace " ")
        (Hash "#")
        (Number "1")))))"##
  );
}
