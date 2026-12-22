use super::*;

#[test]
fn duckdb__select__distinct_on__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT DISTINCT ON (col) col, v FROM t",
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
      (Identifier "col")
      (RParen ")"))
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "col")
      (Comma ",")
      (Whitespace " ")
      (Identifier "v")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

#[test]
fn duckdb__select__exclude__should_parse() {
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
fn duckdb__select__basic__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT 1",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (NumberLiteral
        (Whitespace " ")
        (Number "1")))))"#
  );
}

#[test]
fn duckdb__select__from_table__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT id, name FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "id")
      (Comma ",")
      (Whitespace " ")
      (Identifier "name")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

#[test]
fn duckdb__select__schema_qualified__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT id FROM mydb.t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "id")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (DotExpression
        (Whitespace " ")
        (Identifier "mydb")
        (Dot ".")
        (Identifier "t")))))"#
  );
}

#[test]
fn duckdb__select__alias_as__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT id AS user_id FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (AliasExpression
        (Whitespace " ")
        (Identifier "id")
        (Whitespace " ")
        (KeywordAs "AS")
        (Whitespace " ")
        (Identifier "user_id"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

#[test]
fn duckdb__select__where__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT id FROM t WHERE id > 10",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "id")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t")))
  (WhereClause
    (Whitespace " ")
    (KeywordWhere "WHERE")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "id")
      (Operator
        (Whitespace " ")
        (Gt ">"))
      (NumberLiteral
        (Whitespace " ")
        (Number "10")))))"#
  );
}

#[test]
fn duckdb__select__group_by__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT dept, count(*) FROM t GROUP BY dept",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "dept")
      (Comma ",")
      (CallExpression
        (Whitespace " ")
        (Identifier "count")
        (LParen "(")
        (StarExpression
          (Star "*"))
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t")))
  (GroupByClause
    (Whitespace " ")
    (KeywordGroupBy "GROUP BY")
    (Whitespace " ")
    (Identifier "dept")))"#
  );
}

#[test]
fn duckdb__select__group_by_all__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT dept, count(*) FROM t GROUP BY ALL",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "dept")
      (Comma ",")
      (CallExpression
        (Whitespace " ")
        (Identifier "count")
        (LParen "(")
        (StarExpression
          (Star "*"))
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t")))
  (GroupByClause
    (Whitespace " ")
    (KeywordGroupBy "GROUP BY")
    (SetQuantifier
      (Whitespace " ")
      (KeywordAll "ALL"))))"#
  );
}

#[test]
fn duckdb__select__having__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT dept, count(*) FROM t GROUP BY dept HAVING count(*) > 1",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "dept")
      (Comma ",")
      (CallExpression
        (Whitespace " ")
        (Identifier "count")
        (LParen "(")
        (StarExpression
          (Star "*"))
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t")))
  (GroupByClause
    (Whitespace " ")
    (KeywordGroupBy "GROUP BY")
    (Whitespace " ")
    (Identifier "dept"))
  (HavingClause
    (Whitespace " ")
    (KeywordHaving "HAVING")
    (BinaryExpression
      (CallExpression
        (Whitespace " ")
        (Identifier "count")
        (LParen "(")
        (StarExpression
          (Star "*"))
        (RParen ")"))
      (Operator
        (Whitespace " ")
        (Gt ">"))
      (NumberLiteral
        (Whitespace " ")
        (Number "1")))))"#
  );
}

#[test]
fn duckdb__select__order_by__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT id FROM t ORDER BY id DESC",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "id")))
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
      (Identifier "id")
      (OrderByQualifier
        (Whitespace " ")
        (KeywordDesc "DESC")))))"#
  );
}

#[test]
fn duckdb__select__order_by_all__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT * FROM t ORDER BY ALL",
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
  (OrderByClause
    (Whitespace " ")
    (KeywordOrderBy "ORDER BY")
    (OrderedExpression
      (AllExpression
        (Whitespace " ")
        (KeywordAll "ALL")))))"#
  );
}

#[test]
fn duckdb__select__limit_offset__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT id FROM t LIMIT 10 OFFSET 5",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "id")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t")))
  (LimitClause
    (Whitespace " ")
    (KeywordLimit "LIMIT")
    (NumberLiteral
      (Whitespace " ")
      (Number "10")))
  (OffsetClause
    (Whitespace " ")
    (KeywordOffset "OFFSET")
    (NumberLiteral
      (Whitespace " ")
      (Number "5"))))"#
  );
}

#[test]
fn duckdb__select__star__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT * FROM t",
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
      (Identifier "t"))))"#
  );
}

#[test]
fn duckdb__select__distinct__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT DISTINCT id FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SetQuantifier
      (Whitespace " ")
      (KeywordDistinct "DISTINCT"))
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "id")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

#[test]
fn duckdb__select__returning__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "INSERT INTO t (id) VALUES (1) RETURNING *",
    r#"(InsertStatement
  (KeywordInsert "INSERT")
  (IntoClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (Whitespace " ")
    (Identifier "t")
    (Whitespace " ")
    (LParen "(")
    (Identifier "id")
    (RParen ")"))
  (ValuesClause
    (Whitespace " ")
    (KeywordValues "VALUES")
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (NumberLiteral
        (Number "1"))
      (RParen ")")))
  (ReturningClause
    (Whitespace " ")
    (KeywordReturning "RETURNING")
    (StarExpression
      (Whitespace " ")
      (Star "*"))))"#
  );
}

#[test]
fn duckdb__select__count_distinct__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT count(DISTINCT id) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (CallExpression
        (Whitespace " ")
        (Identifier "count")
        (LParen "(")
        (SetQuantifier
          (KeywordDistinct "DISTINCT"))
        (Whitespace " ")
        (Identifier "id")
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
fn duckdb__select__all_quantifier__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT ALL id FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SetQuantifier
      (Whitespace " ")
      (KeywordAll "ALL"))
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "id")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

#[test]
fn duckdb__select__from_unnest__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT * FROM unnest([1,2,3]) AS t(v)",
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
        (CallExpression
          (Whitespace " ")
          (Identifier "unnest")
          (LParen "(")
          (ArrayExpression
            (LBracket "[")
            (NumberLiteral
              (Number "1"))
            (Comma ",")
            (NumberLiteral
              (Number "2"))
            (Comma ",")
            (NumberLiteral
              (Number "3"))
            (RBracket "]"))
          (RParen ")"))
        (Whitespace " ")
        (KeywordAs "AS")
        (Whitespace " ")
        (Identifier "t")
        (LParen "(")
        (Identifier "v")
        (RParen ")")))))"#
  );
}

#[test]
fn duckdb__select__from_values__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT * FROM (VALUES (1, 2)) AS t(a, b)",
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
        (SubqueryExpression
          (Whitespace " ")
          (LParen "(")
          (SelectStatement
            (ValuesClause
              (KeywordValues "VALUES")
              (TupleExpression
                (Whitespace " ")
                (LParen "(")
                (NumberLiteral
                  (Number "1"))
                (Comma ",")
                (NumberLiteral
                  (Whitespace " ")
                  (Number "2"))
                (RParen ")"))))
          (RParen ")"))
        (Whitespace " ")
        (KeywordAs "AS")
        (Whitespace " ")
        (Identifier "t")
        (LParen "(")
        (Identifier "a")
        (Comma ",")
        (Whitespace " ")
        (Identifier "b")
        (RParen ")")))))"#
  );
}

#[test]
fn duckdb__select__comma_join__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT * FROM a, b WHERE a.id = b.id",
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
      (Identifier "a"))
    (Comma ",")
    (TableExpression
      (Whitespace " ")
      (Identifier "b")))
  (WhereClause
    (Whitespace " ")
    (KeywordWhere "WHERE")
    (BinaryExpression
      (DotExpression
        (Whitespace " ")
        (Identifier "a")
        (Dot ".")
        (Identifier "id"))
      (Operator
        (Whitespace " ")
        (Eq "="))
      (DotExpression
        (Whitespace " ")
        (Identifier "b")
        (Dot ".")
        (Identifier "id")))))"#
  );
}

#[test]
fn duckdb__select__from_table_function__range__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT * FROM range(10)",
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
        (KeywordRange "range")
        (LParen "(")
        (NumberLiteral
          (Number "10"))
        (RParen ")")))))"#
  );
}

#[test]
fn duckdb__select__from_table_function__read_csv__should_parse() {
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
