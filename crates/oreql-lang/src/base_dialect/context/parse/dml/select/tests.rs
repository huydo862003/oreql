use crate::assert_tree;
use crate::base_dialect::context::ParserContext;
use crate::base_dialect::{
  DialectParser, DialectParserConfig, DialectTokenizerConfig, WithClauseConfig,
};
use crate::tests::utils::{TestBaseDialect, render_sexpr};
use crate::types::{
  AstNode, ExceptExpression, JoinExpression, JoinOnClause, JoinUsingClause, LateralExpression,
  OreqlDiagnosticKind, OreqlStringPool, PivotExpression, SelectExceptClause, SelectReplaceClause,
  SelectStatement, TableAliasExpression, TableSampleExpression, UnionExpression, UnnestExpression,
  UnpivotExpression,
};

/// Simple SELECT with column list
#[test]
fn select_columns() {
  assert_tree!(
    "SELECT a, b, c FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (ColumnReference
      (Whitespace " ")
      (Identifier "a"))
    (Comma ",")
    (ColumnReference
      (Whitespace " ")
      (Identifier "b"))
    (Comma ",")
    (ColumnReference
      (Whitespace " ")
      (Identifier "c")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableReference
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

/// SELECT with WHERE clause
#[test]
fn select_with_where() {
  assert_tree!(
    "SELECT x FROM t WHERE x > 0",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (ColumnReference
      (Whitespace " ")
      (Identifier "x")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableReference
      (Whitespace " ")
      (Identifier "t")))
  (WhereClause
    (Whitespace " ")
    (KeywordWhere "WHERE")
    (BinaryExpression
      (ColumnReference
        (Whitespace " ")
        (Identifier "x"))
      (Operator
        (Whitespace " ")
        (Gt ">"))
      (NumberLiteral
        (Whitespace " ")
        (Number "0")))))"#
  );
}

/// SELECT DISTINCT
#[test]
fn select_distinct() {
  assert_tree!(
    "SELECT DISTINCT a FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SetQuantifier
      (Whitespace " ")
      (KeywordDistinct "DISTINCT"))
    (ColumnReference
      (Whitespace " ")
      (Identifier "a")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableReference
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

/// SELECT with GROUP BY and HAVING
#[test]
fn select_group_by_having() {
  assert_tree!(
    "SELECT a, count(b) FROM t GROUP BY a HAVING count(b) > 1",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (ColumnReference
      (Whitespace " ")
      (Identifier "a"))
    (Comma ",")
    (FunctionCall
      (ColumnReference
        (Whitespace " ")
        (Identifier "count"))
      (LParen "(")
      (ColumnReference
        (Identifier "b"))
      (RParen ")")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableReference
      (Whitespace " ")
      (Identifier "t")))
  (GroupByClause
    (Whitespace " ")
    (KeywordGroupBy "GROUP BY")
    (ColumnReference
      (Whitespace " ")
      (Identifier "a")))
  (HavingClause
    (Whitespace " ")
    (KeywordHaving "HAVING")
    (BinaryExpression
      (FunctionCall
        (ColumnReference
          (Whitespace " ")
          (Identifier "count"))
        (LParen "(")
        (ColumnReference
          (Identifier "b"))
        (RParen ")"))
      (Operator
        (Whitespace " ")
        (Gt ">"))
      (NumberLiteral
        (Whitespace " ")
        (Number "1")))))"#
  );
}

/// SELECT with ORDER BY, LIMIT, OFFSET
#[test]
fn select_order_limit_offset() {
  assert_tree!(
    "SELECT a FROM t ORDER BY a DESC LIMIT 10 OFFSET 5",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (ColumnReference
      (Whitespace " ")
      (Identifier "a")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableReference
      (Whitespace " ")
      (Identifier "t")))
  (OrderByClause
    (Whitespace " ")
    (KeywordOrderBy "ORDER BY")
    (OrderedExpression
      (ColumnReference
        (Whitespace " ")
        (Identifier "a"))
      (OrderByQualifier
        (Whitespace " ")
        (KeywordDesc "DESC"))))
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

/// SELECT with expression alias wraps in AliasExpression
#[test]
fn select_with_alias() {
  assert_tree!(
    "SELECT a + b AS total FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (AliasExpression
      (BinaryExpression
        (ColumnReference
          (Whitespace " ")
          (Identifier "a"))
        (Operator
          (Whitespace " ")
          (Plus "+"))
        (ColumnReference
          (Whitespace " ")
          (Identifier "b")))
      (Whitespace " ")
      (KeywordAs "AS")
      (Whitespace " ")
      (Identifier "total")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableReference
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

/// Duplicate WHERE wraps the second WHERE in an ErrorNode
#[test]
fn select_duplicate_where_produces_error() {
  assert_tree!(
    "SELECT a FROM t WHERE x > 0 WHERE y > 0",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (ColumnReference
      (Whitespace " ")
      (Identifier "a")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableReference
      (Whitespace " ")
      (Identifier "t")))
  (WhereClause
    (Whitespace " ")
    (KeywordWhere "WHERE")
    (BinaryExpression
      (ColumnReference
        (Whitespace " ")
        (Identifier "x"))
      (Operator
        (Whitespace " ")
        (Gt ">"))
      (NumberLiteral
        (Whitespace " ")
        (Number "0"))))
  (ErrorNode
    (Whitespace " ")
    (KeywordWhere "WHERE")
    (Whitespace " ")
    (Identifier "y")
    (Whitespace " ")
    (Gt ">")
    (Whitespace " ")
    (Number "0")))"#,
    vec![OreqlDiagnosticKind::UnexpectedToken]
  );
}

/// WHERE after GROUP BY wraps trailing tokens in an ErrorNode
#[test]
fn select_where_after_group_by_produces_error() {
  assert_tree!(
    "SELECT a FROM t GROUP BY a WHERE x > 0",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (ColumnReference
      (Whitespace " ")
      (Identifier "a")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableReference
      (Whitespace " ")
      (Identifier "t")))
  (GroupByClause
    (Whitespace " ")
    (KeywordGroupBy "GROUP BY")
    (ColumnReference
      (Whitespace " ")
      (Identifier "a")))
  (ErrorNode
    (Whitespace " ")
    (KeywordWhere "WHERE")
    (Whitespace " ")
    (Identifier "x")
    (Whitespace " ")
    (Gt ">")
    (Whitespace " ")
    (Number "0")))"#,
    vec![OreqlDiagnosticKind::UnexpectedToken]
  );
}

/// OFFSET before LIMIT wraps LIMIT in ErrorNode (strict clause ordering)
#[test]
fn select_offset_before_limit_produces_error() {
  assert_tree!(
    "SELECT a FROM t OFFSET 5 LIMIT 10",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (ColumnReference
      (Whitespace " ")
      (Identifier "a")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableReference
      (Whitespace " ")
      (Identifier "t")))
  (OffsetClause
    (Whitespace " ")
    (KeywordOffset "OFFSET")
    (NumberLiteral
      (Whitespace " ")
      (Number "5")))
  (ErrorNode
    (Whitespace " ")
    (KeywordLimit "LIMIT")
    (Whitespace " ")
    (Number "10")))"#,
    vec![OreqlDiagnosticKind::UnexpectedToken]
  );
}

/// WITH/CTE clause: basic CTE followed by SELECT
#[test]
fn select_with_cte() {
  assert_tree!(
    "WITH cte AS (SELECT 1) SELECT * FROM cte",
    r#"(SelectStatement
  (WithClause
    (KeywordWith "WITH")
    (CommonTableExpressionClause
      (Whitespace " ")
      (Identifier "cte")
      (Whitespace " ")
      (KeywordAs "AS")
      (Whitespace " ")
      (LParen "(")
      (SelectStatement
        (SelectClause
          (KeywordSelect "SELECT")
          (NumberLiteral
            (Whitespace " ")
            (Number "1"))))
      (RParen ")")))
  (SelectClause
    (Whitespace " ")
    (KeywordSelect "SELECT")
    (StarExpression
      (Whitespace " ")
      (Star "*")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableReference
      (Whitespace " ")
      (Identifier "cte"))))"#
  );
}

/// WITH/CTE clause: CTE with explicit column list
#[test]
fn select_with_cte_columns() {
  assert_tree!(
    "WITH cte (a, b) AS (SELECT 1, 2) SELECT * FROM cte",
    r#"(SelectStatement
  (WithClause
    (KeywordWith "WITH")
    (CommonTableExpressionClause
      (Whitespace " ")
      (Identifier "cte")
      (Whitespace " ")
      (LParen "(")
      (ColumnReference
        (Identifier "a"))
      (Comma ",")
      (ColumnReference
        (Whitespace " ")
        (Identifier "b"))
      (RParen ")")
      (Whitespace " ")
      (KeywordAs "AS")
      (Whitespace " ")
      (LParen "(")
      (SelectStatement
        (SelectClause
          (KeywordSelect "SELECT")
          (NumberLiteral
            (Whitespace " ")
            (Number "1"))
          (Comma ",")
          (NumberLiteral
            (Whitespace " ")
            (Number "2"))))
      (RParen ")")))
  (SelectClause
    (Whitespace " ")
    (KeywordSelect "SELECT")
    (StarExpression
      (Whitespace " ")
      (Star "*")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableReference
      (Whitespace " ")
      (Identifier "cte"))))"#
  );
}

/// Subquery in EXISTS: `(SELECT ...)` becomes a SubqueryExpression with no trailing error
#[test]
fn exists_with_subquery() {
  assert_tree!(
    "SELECT EXISTS (SELECT 1)",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (ExistsExpression
      (Whitespace " ")
      (KeywordExists "EXISTS")
      (SubqueryExpression
        (Whitespace " ")
        (LParen "(")
        (SelectStatement
          (SelectClause
            (KeywordSelect "SELECT")
            (NumberLiteral
              (Whitespace " ")
              (Number "1"))))
        (RParen ")")))))"#
  );
}

/// Table alias in FROM: `table AS alias`
#[test]
fn select_table_alias() {
  assert_tree!(
    "SELECT t.a FROM my_table AS t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (DotExpression
      (ColumnReference
        (Whitespace " ")
        (Identifier "t"))
      (Dot ".")
      (Identifier "a")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableAliasExpression
      (TableReference
        (Whitespace " ")
        (Identifier "my_table"))
      (Whitespace " ")
      (KeywordAs "AS")
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

/// Subquery in FROM: `(SELECT ...) AS alias` becomes a SubqueryExpression wrapped in TableAliasExpression
#[test]
fn select_from_subquery() {
  assert_tree!(
    "SELECT a FROM (SELECT 1 AS a) AS sub",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (ColumnReference
      (Whitespace " ")
      (Identifier "a")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableAliasExpression
      (SubqueryExpression
        (Whitespace " ")
        (LParen "(")
        (SelectStatement
          (SelectClause
            (KeywordSelect "SELECT")
            (AliasExpression
              (NumberLiteral
                (Whitespace " ")
                (Number "1"))
              (Whitespace " ")
              (KeywordAs "AS")
              (Whitespace " ")
              (Identifier "a"))))
        (RParen ")"))
      (Whitespace " ")
      (KeywordAs "AS")
      (Whitespace " ")
      (Identifier "sub"))))"#
  );
}

/// SELECT without FROM
#[test]
fn select_without_from() {
  assert_tree!(
    "SELECT 1 + 2",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (BinaryExpression
      (NumberLiteral
        (Whitespace " ")
        (Number "1"))
      (Operator
        (Whitespace " ")
        (Plus "+"))
      (NumberLiteral
        (Whitespace " ")
        (Number "2")))))"#
  );
}

/// Bare table alias without AS keyword
#[test]
fn select_bare_table_alias() {
  assert_tree!(
    "SELECT t.a FROM my_table t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (DotExpression
      (ColumnReference
        (Whitespace " ")
        (Identifier "t"))
      (Dot ".")
      (Identifier "a")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableAliasExpression
      (TableReference
        (Whitespace " ")
        (Identifier "my_table"))
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

/// Clause keyword after table is not consumed as bare alias
#[test]
fn select_clause_keyword_not_parsed_as_bare_alias() {
  assert_tree!(
    "SELECT a FROM t WHERE a > 0",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (ColumnReference
      (Whitespace " ")
      (Identifier "a")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableReference
      (Whitespace " ")
      (Identifier "t")))
  (WhereClause
    (Whitespace " ")
    (KeywordWhere "WHERE")
    (BinaryExpression
      (ColumnReference
        (Whitespace " ")
        (Identifier "a"))
      (Operator
        (Whitespace " ")
        (Gt ">"))
      (NumberLiteral
        (Whitespace " ")
        (Number "0")))))"#
  );
}

/// UNION of two SELECT statements
#[test]
fn select_union() {
  assert_tree!(
    "SELECT a FROM t UNION SELECT b FROM s",
    r#"(UnionExpression
  (SelectStatement
    (SelectClause
      (KeywordSelect "SELECT")
      (ColumnReference
        (Whitespace " ")
        (Identifier "a")))
    (FromClause
      (Whitespace " ")
      (KeywordFrom "FROM")
      (TableReference
        (Whitespace " ")
        (Identifier "t"))))
  (Whitespace " ")
  (KeywordUnion "UNION")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (ColumnReference
        (Whitespace " ")
        (Identifier "b")))
    (FromClause
      (Whitespace " ")
      (KeywordFrom "FROM")
      (TableReference
        (Whitespace " ")
        (Identifier "s")))))"#
  );
}

/// UNION ALL preserves the SetQuantifier node
#[test]
fn select_union_all() {
  assert_tree!(
    "SELECT 1 UNION ALL SELECT 2",
    r#"(UnionExpression
  (SelectStatement
    (SelectClause
      (KeywordSelect "SELECT")
      (NumberLiteral
        (Whitespace " ")
        (Number "1"))))
  (Whitespace " ")
  (KeywordUnion "UNION")
  (SetQuantifier
    (Whitespace " ")
    (KeywordAll "ALL"))
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (NumberLiteral
        (Whitespace " ")
        (Number "2")))))"#
  );
}

/// INTERSECT of two SELECT statements
#[test]
fn select_intersect() {
  assert_tree!(
    "SELECT a FROM t INTERSECT SELECT a FROM s",
    r#"(IntersectExpression
  (SelectStatement
    (SelectClause
      (KeywordSelect "SELECT")
      (ColumnReference
        (Whitespace " ")
        (Identifier "a")))
    (FromClause
      (Whitespace " ")
      (KeywordFrom "FROM")
      (TableReference
        (Whitespace " ")
        (Identifier "t"))))
  (Whitespace " ")
  (KeywordIntersect "INTERSECT")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (ColumnReference
        (Whitespace " ")
        (Identifier "a")))
    (FromClause
      (Whitespace " ")
      (KeywordFrom "FROM")
      (TableReference
        (Whitespace " ")
        (Identifier "s")))))"#
  );
}

/// EXCEPT of two SELECT statements
#[test]
fn select_except() {
  assert_tree!(
    "SELECT a FROM t EXCEPT SELECT a FROM s",
    r#"(ExceptExpression
  (SelectStatement
    (SelectClause
      (KeywordSelect "SELECT")
      (ColumnReference
        (Whitespace " ")
        (Identifier "a")))
    (FromClause
      (Whitespace " ")
      (KeywordFrom "FROM")
      (TableReference
        (Whitespace " ")
        (Identifier "t"))))
  (Whitespace " ")
  (KeywordExcept "EXCEPT")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (ColumnReference
        (Whitespace " ")
        (Identifier "a")))
    (FromClause
      (Whitespace " ")
      (KeywordFrom "FROM")
      (TableReference
        (Whitespace " ")
        (Identifier "s")))))"#
  );
}

/// Three-way UNION chains left-associatively via nested UnionExpression nodes
#[test]
fn select_union_chain() {
  assert_tree!(
    "SELECT 1 UNION SELECT 2 UNION SELECT 3",
    r#"(UnionExpression
  (UnionExpression
    (SelectStatement
      (SelectClause
        (KeywordSelect "SELECT")
        (NumberLiteral
          (Whitespace " ")
          (Number "1"))))
    (Whitespace " ")
    (KeywordUnion "UNION")
    (SelectStatement
      (SelectClause
        (Whitespace " ")
        (KeywordSelect "SELECT")
        (NumberLiteral
          (Whitespace " ")
          (Number "2")))))
  (Whitespace " ")
  (KeywordUnion "UNION")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (NumberLiteral
        (Whitespace " ")
        (Number "3")))))"#
  );
}

/// GROUP BY with mixed ROLLUP inline
#[test]
fn select_group_by_rollup() {
  assert_tree!(
    "SELECT a, b FROM t GROUP BY a, ROLLUP(b, c)",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (ColumnReference
      (Whitespace " ")
      (Identifier "a"))
    (Comma ",")
    (ColumnReference
      (Whitespace " ")
      (Identifier "b")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableReference
      (Whitespace " ")
      (Identifier "t")))
  (GroupByClause
    (Whitespace " ")
    (KeywordGroupBy "GROUP BY")
    (ColumnReference
      (Whitespace " ")
      (Identifier "a"))
    (Comma ",")
    (Rollup
      (Whitespace " ")
      (KeywordRollup "ROLLUP")
      (LParen "(")
      (ColumnReference
        (Identifier "b"))
      (Comma ",")
      (ColumnReference
        (Whitespace " ")
        (Identifier "c"))
      (RParen ")"))))"#
  );
}

/// GROUP BY with CUBE inline
#[test]
fn select_group_by_cube() {
  assert_tree!(
    "SELECT a FROM t GROUP BY CUBE(a, b)",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (ColumnReference
      (Whitespace " ")
      (Identifier "a")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableReference
      (Whitespace " ")
      (Identifier "t")))
  (GroupByClause
    (Whitespace " ")
    (KeywordGroupBy "GROUP BY")
    (Cube
      (Whitespace " ")
      (KeywordCube "CUBE")
      (LParen "(")
      (ColumnReference
        (Identifier "a"))
      (Comma ",")
      (ColumnReference
        (Whitespace " ")
        (Identifier "b"))
      (RParen ")"))))"#
  );
}

/// LIMIT with MySQL comma syntax: `LIMIT offset, count`
#[test]
fn select_limit_comma_offset() {
  assert_tree!(
    "SELECT a FROM t LIMIT 10, 20",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (ColumnReference
      (Whitespace " ")
      (Identifier "a")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableReference
      (Whitespace " ")
      (Identifier "t")))
  (LimitClause
    (Whitespace " ")
    (KeywordLimit "LIMIT")
    (NumberLiteral
      (Whitespace " ")
      (Number "10"))
    (Comma ",")
    (NumberLiteral
      (Whitespace " ")
      (Number "20"))))"#
  );
}

/// FETCH FIRST n ROWS ONLY clause
#[test]
fn select_fetch_first_rows_only() {
  assert_tree!(
    "SELECT a FROM t FETCH FIRST 5 ROWS ONLY",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (ColumnReference
      (Whitespace " ")
      (Identifier "a")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableReference
      (Whitespace " ")
      (Identifier "t")))
  (FetchClause
    (Whitespace " ")
    (KeywordFetch "FETCH")
    (Whitespace " ")
    (KeywordFirst "FIRST")
    (NumberLiteral
      (Whitespace " ")
      (Number "5"))
    (Whitespace " ")
    (KeywordRows "ROWS")
    (Whitespace " ")
    (KeywordOnly "ONLY")))"#
  );
}

/// QUALIFY clause filters window function results
#[test]
fn select_qualify_clause() {
  assert_tree!(
    "SELECT a FROM t QUALIFY row_number() > 1",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (ColumnReference
      (Whitespace " ")
      (Identifier "a")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableReference
      (Whitespace " ")
      (Identifier "t")))
  (QualifyClause
    (Whitespace " ")
    (KeywordQualify "QUALIFY")
    (BinaryExpression
      (FunctionCall
        (ColumnReference
          (Whitespace " ")
          (Identifier "row_number"))
        (LParen "(")
        (RParen ")"))
      (Operator
        (Whitespace " ")
        (Gt ">"))
      (NumberLiteral
        (Whitespace " ")
        (Number "1")))))"#
  );
}

/// Basic inner JOIN with ON condition
#[test]
fn select_inner_join() {
  assert_tree!(
    "SELECT a FROM t1 JOIN t2 ON t1.id = t2.id",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (ColumnReference
      (Whitespace " ")
      (Identifier "a")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (JoinExpression
      (TableReference
        (Whitespace " ")
        (Identifier "t1"))
      (Whitespace " ")
      (KeywordJoin "JOIN")
      (TableReference
        (Whitespace " ")
        (Identifier "t2"))
      (JoinOnClause
        (Whitespace " ")
        (KeywordOn "ON")
        (BinaryExpression
          (DotExpression
            (ColumnReference
              (Whitespace " ")
              (Identifier "t1"))
            (Dot ".")
            (Identifier "id"))
          (Operator
            (Whitespace " ")
            (Eq "="))
          (DotExpression
            (ColumnReference
              (Whitespace " ")
              (Identifier "t2"))
            (Dot ".")
            (Identifier "id")))))))"#
  );
}

/// LEFT JOIN with ON condition
#[test]
fn select_left_join() {
  assert_tree!(
    "SELECT a FROM t1 LEFT JOIN t2 ON t1.id = t2.id",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (ColumnReference
      (Whitespace " ")
      (Identifier "a")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (JoinExpression
      (TableReference
        (Whitespace " ")
        (Identifier "t1"))
      (Whitespace " ")
      (KeywordLeft "LEFT")
      (Whitespace " ")
      (KeywordJoin "JOIN")
      (TableReference
        (Whitespace " ")
        (Identifier "t2"))
      (JoinOnClause
        (Whitespace " ")
        (KeywordOn "ON")
        (BinaryExpression
          (DotExpression
            (ColumnReference
              (Whitespace " ")
              (Identifier "t1"))
            (Dot ".")
            (Identifier "id"))
          (Operator
            (Whitespace " ")
            (Eq "="))
          (DotExpression
            (ColumnReference
              (Whitespace " ")
              (Identifier "t2"))
            (Dot ".")
            (Identifier "id")))))))"#
  );
}

/// CROSS JOIN has no ON or USING clause
#[test]
fn select_cross_join() {
  assert_tree!(
    "SELECT a FROM t1 CROSS JOIN t2",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (ColumnReference
      (Whitespace " ")
      (Identifier "a")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (JoinExpression
      (TableReference
        (Whitespace " ")
        (Identifier "t1"))
      (Whitespace " ")
      (KeywordCross "CROSS")
      (Whitespace " ")
      (KeywordJoin "JOIN")
      (TableReference
        (Whitespace " ")
        (Identifier "t2")))))"#
  );
}

/// JOIN with USING (column list)
#[test]
fn select_join_using() {
  assert_tree!(
    "SELECT a FROM t1 JOIN t2 USING (id)",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (ColumnReference
      (Whitespace " ")
      (Identifier "a")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (JoinExpression
      (TableReference
        (Whitespace " ")
        (Identifier "t1"))
      (Whitespace " ")
      (KeywordJoin "JOIN")
      (TableReference
        (Whitespace " ")
        (Identifier "t2"))
      (JoinUsingClause
        (Whitespace " ")
        (KeywordUsing "USING")
        (Whitespace " ")
        (LParen "(")
        (ColumnReference
          (Identifier "id"))
        (RParen ")")))))"#
  );
}

/// Bare select-item alias without AS keyword
#[test]
fn select_bare_item_alias() {
  assert_tree!(
    "SELECT a total FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (AliasExpression
      (ColumnReference
        (Whitespace " ")
        (Identifier "a"))
      (Whitespace " ")
      (Identifier "total")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableReference
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

/// FOR UPDATE clause locks selected rows
#[test]
fn select_for_update() {
  assert_tree!(
    "SELECT a FROM t FOR UPDATE",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (ColumnReference
      (Whitespace " ")
      (Identifier "a")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableReference
      (Whitespace " ")
      (Identifier "t")))
  (ForUpdateClause
    (Whitespace " ")
    (KeywordFor "FOR")
    (Whitespace " ")
    (KeywordUpdate "UPDATE")))"#
  );
}

/// LEFT JOIN combined with WHERE clause
#[test]
fn select_join_with_where() {
  assert_tree!(
    "SELECT a FROM t1 LEFT JOIN t2 ON t1.id = t2.id WHERE t2.id IS NULL",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (ColumnReference
      (Whitespace " ")
      (Identifier "a")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (JoinExpression
      (TableReference
        (Whitespace " ")
        (Identifier "t1"))
      (Whitespace " ")
      (KeywordLeft "LEFT")
      (Whitespace " ")
      (KeywordJoin "JOIN")
      (TableReference
        (Whitespace " ")
        (Identifier "t2"))
      (JoinOnClause
        (Whitespace " ")
        (KeywordOn "ON")
        (BinaryExpression
          (DotExpression
            (ColumnReference
              (Whitespace " ")
              (Identifier "t1"))
            (Dot ".")
            (Identifier "id"))
          (Operator
            (Whitespace " ")
            (Eq "="))
          (DotExpression
            (ColumnReference
              (Whitespace " ")
              (Identifier "t2"))
            (Dot ".")
            (Identifier "id"))))))
  (WhereClause
    (Whitespace " ")
    (KeywordWhere "WHERE")
    (IsExpression
      (DotExpression
        (ColumnReference
          (Whitespace " ")
          (Identifier "t2"))
        (Dot ".")
        (Identifier "id"))
      (Whitespace " ")
      (KeywordIs "IS")
      (NullLiteral
        (Whitespace " ")
        (KeywordNull "NULL")))))"#
  );
}

/// WINDOW clause with multiple window definitions
#[test]
fn select_window_multiple_definitions() {
  assert_tree!(
    "SELECT a FROM t WINDOW w AS (a), w2 AS (b)",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (ColumnReference
      (Whitespace " ")
      (Identifier "a")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableReference
      (Whitespace " ")
      (Identifier "t")))
  (WindowClause
    (Whitespace " ")
    (KeywordWindow "WINDOW")
    (WindowDefinition
      (Whitespace " ")
      (Identifier "w")
      (Whitespace " ")
      (KeywordAs "AS")
      (WindowSpecification
        (Whitespace " ")
        (LParen "(")
        (Identifier "a")
        (RParen ")")))
    (Comma ",")
    (WindowDefinition
      (Whitespace " ")
      (Identifier "w2")
      (Whitespace " ")
      (KeywordAs "AS")
      (WindowSpecification
        (Whitespace " ")
        (LParen "(")
        (Identifier "b")
        (RParen ")")))))"#
  );
}

/// CTE with optional AS: dialect that sets cte_as_required = false allows omitting AS
#[test]
fn select_cte_as_optional() {
  struct OptionalAsDialect;

  impl DialectParser for OptionalAsDialect {
    fn tokenizer_config() -> &'static DialectTokenizerConfig<Self> {
      static CONFIG: std::sync::LazyLock<DialectTokenizerConfig<OptionalAsDialect>> =
        std::sync::LazyLock::new(DialectTokenizerConfig::default);
      &CONFIG
    }
    fn parser_config() -> &'static DialectParserConfig<Self> {
      static CONFIG: std::sync::LazyLock<DialectParserConfig<OptionalAsDialect>> =
        std::sync::LazyLock::new(DialectParserConfig::default);
      &CONFIG
    }
    fn parse_with_clause(context: &mut ParserContext<'_>) {
      let mut config = WithClauseConfig::from_dialect::<Self>();
      config.cte_as_required = false;
      context.parse_with_clause::<Self>(&config);
    }
  }

  let sql = "WITH cte (SELECT 1) SELECT * FROM cte";
  let pool = OreqlStringPool::new(sql);
  let mut ctx = ParserContext::new(&pool);
  OptionalAsDialect::parse_statement(&mut ctx);
  assert!(
    ctx.diagnostics.is_empty(),
    "unexpected diagnostics: {:?}",
    ctx.diagnostics
  );
  let tree = ctx.builder.finish();
  let output = render_sexpr(tree.root(), &pool, 0);
  let expected = r#"(SelectStatement
  (WithClause
    (KeywordWith "WITH")
    (CommonTableExpressionClause
      (Whitespace " ")
      (Identifier "cte")
      (Whitespace " ")
      (LParen "(")
      (SelectStatement
        (SelectClause
          (KeywordSelect "SELECT")
          (NumberLiteral
            (Whitespace " ")
            (Number "1"))))
      (RParen ")")))
  (SelectClause
    (Whitespace " ")
    (KeywordSelect "SELECT")
    (StarExpression
      (Whitespace " ")
      (Star "*")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableReference
      (Whitespace " ")
      (Identifier "cte"))))"#;
  assert_eq!(output, expected, "\ninput: {sql:?}");
}

/// Stray `)` at top level produces diagnostics
#[test]
fn select_stray_rparen_produces_error() {
  let pool = OreqlStringPool::new("SELECT 1)");
  let mut ctx = ParserContext::new(&pool);
  TestBaseDialect::parse_statement(&mut ctx);
  assert!(
    !ctx.diagnostics.is_empty(),
    "stray ) should produce diagnostics"
  );
}

/// Stray `)` followed by more tokens produces diagnostics
#[test]
fn select_stray_rparen_with_trailing_produces_error() {
  let pool = OreqlStringPool::new("SELECT 1) + 2");
  let mut ctx = ParserContext::new(&pool);
  TestBaseDialect::parse_statement(&mut ctx);
  assert!(
    !ctx.diagnostics.is_empty(),
    "stray tokens should produce diagnostics"
  );
}

/// Recursive UNION CTE and JOIN ON/USING expose typed AST accessors
#[test]
fn select_typed_cte_union_and_join_clauses() {
  let pool = OreqlStringPool::new(
    "WITH RECURSIVE nums (n) AS (SELECT 1 UNION ALL SELECT n + 1 FROM nums WHERE n < 5) SELECT * FROM nums JOIN t ON nums.n = t.id JOIN u USING (id)",
  );
  let mut ctx = ParserContext::new(&pool);
  TestBaseDialect::parse_statement(&mut ctx);
  assert!(
    ctx.diagnostics.is_empty(),
    "{:?}",
    ctx.diagnostics
  );
  let tree = ctx.builder.finish();
  let statement = SelectStatement::cast(tree.root()).unwrap();
  let cte = statement.with_clause().unwrap().ctes().next().unwrap();
  assert_eq!(cte.columns().count(), 1);
  assert!(cte.query().is_some());

  let outer_join = statement
    .from_clause()
    .unwrap()
    .tables()
    .find_map(|table| JoinExpression::cast(table.syntax()))
    .unwrap();
  let using_clause = JoinUsingClause::cast(outer_join.join_clause().unwrap().syntax()).unwrap();
  assert_eq!(using_clause.columns().count(), 1);

  let inner_join = JoinExpression::cast(outer_join.left().unwrap().syntax()).unwrap();
  let on_clause = JoinOnClause::cast(inner_join.join_clause().unwrap().syntax()).unwrap();
  assert!(on_clause.condition().is_some());
}

/// OFFSET ROWS + FETCH, chained/parenthesized UNION, GROUP BY modifiers, LIMIT offset/count, WINDOW specs, VALUES alias columns
#[test]
fn select_fixed_clause_and_query_ast_fields() {
  // OFFSET ... ROWS FETCH NEXT ... ROWS ONLY
  let pool =
    OreqlStringPool::new("SELECT a FROM t ORDER BY a OFFSET 5 ROWS FETCH NEXT 10 ROWS ONLY");
  let mut ctx = ParserContext::new(&pool);
  TestBaseDialect::parse_statement(&mut ctx);
  assert!(
    ctx.diagnostics.is_empty(),
    "{:?}",
    ctx.diagnostics
  );
  let tree = ctx.builder.finish();
  let statement = SelectStatement::cast(tree.root()).unwrap();
  assert!(statement.offset_clause().unwrap().count().is_some());
  assert!(statement.fetch_clause().unwrap().count().is_some());

  // Chained UNION exposes inner UnionExpression as `left()`
  let pool = OreqlStringPool::new("SELECT 1 UNION SELECT 2 UNION SELECT 3");
  let mut ctx = ParserContext::new(&pool);
  TestBaseDialect::parse_statement(&mut ctx);
  assert!(
    ctx.diagnostics.is_empty(),
    "{:?}",
    ctx.diagnostics
  );
  let tree = ctx.builder.finish();
  let outer_union = UnionExpression::cast(tree.root()).unwrap();
  let inner_union = UnionExpression::cast(outer_union.left().unwrap().syntax()).unwrap();
  assert!(inner_union.left().is_some());
  assert!(inner_union.right().is_some());
  assert!(outer_union.right().is_some());

  // Parenthesized top-level UNION
  let pool = OreqlStringPool::new("(SELECT 1) UNION (SELECT 2)");
  let mut ctx = ParserContext::new(&pool);
  TestBaseDialect::parse_statement(&mut ctx);
  assert!(
    ctx.diagnostics.is_empty(),
    "{:?}",
    ctx.diagnostics
  );
  let tree = ctx.builder.finish();
  let union_expr = UnionExpression::cast(tree.root()).unwrap();
  assert!(union_expr.left().is_some());
  assert!(union_expr.right().is_some());

  // GROUP BY ALL with multiple grouping modifiers + MySQL LIMIT offset, count
  let pool =
    OreqlStringPool::new("SELECT a, b FROM t GROUP BY ALL a, ROLLUP(b), CUBE(c) LIMIT 5, 10");
  let mut ctx = ParserContext::new(&pool);
  TestBaseDialect::parse_statement(&mut ctx);
  assert!(
    ctx.diagnostics.is_empty(),
    "{:?}",
    ctx.diagnostics
  );
  let tree = ctx.builder.finish();
  let statement = SelectStatement::cast(tree.root()).unwrap();
  let group_by = statement.group_by_clause().unwrap();
  assert!(group_by.set_quantifier().is_some());
  assert_eq!(group_by.grouping_modifiers().count(), 2);
  let limit = statement.limit_clause().unwrap();
  assert!(limit.count().is_some());
  assert!(limit.offset().is_some());

  // Multiple WINDOW definitions with full WindowSpecification
  let pool = OreqlStringPool::new(
    "SELECT a FROM t WINDOW w1 AS (PARTITION BY a ORDER BY b), w2 AS (ORDER BY c)",
  );
  let mut ctx = ParserContext::new(&pool);
  TestBaseDialect::parse_statement(&mut ctx);
  assert!(
    ctx.diagnostics.is_empty(),
    "{:?}",
    ctx.diagnostics
  );
  let tree = ctx.builder.finish();
  let statement = SelectStatement::cast(tree.root()).unwrap();
  let definitions: Vec<_> = statement.window_clause().unwrap().definitions().collect();
  assert_eq!(definitions.len(), 2);
  assert!(definitions[0].name().is_some());
  assert!(definitions[0].window_specification().is_some());
  assert!(definitions[1].window_specification().is_some());

  // (VALUES (...)) table subquery with column alias list
  let pool = OreqlStringPool::new("SELECT * FROM (VALUES (1, 2)) AS t (a, b)");
  let mut ctx = ParserContext::new(&pool);
  TestBaseDialect::parse_statement(&mut ctx);
  assert!(
    ctx.diagnostics.is_empty(),
    "{:?}",
    ctx.diagnostics
  );
  let tree = ctx.builder.finish();
  let statement = SelectStatement::cast(tree.root()).unwrap();
  let table_alias = statement
    .from_clause()
    .unwrap()
    .tables()
    .find_map(|table| TableAliasExpression::cast(table.syntax()))
    .unwrap();
  assert!(table_alias.table().is_some());
  assert!(table_alias.alias().is_some());
  assert_eq!(table_alias.columns().count(), 2);
}

/// SELECT extensions: trailing ORDER BY/LIMIT on UNION, DISTINCT ON, TOP, * EXCEPT/EXCLUDE/REPLACE, FROM-first
#[test]
fn select_dialect_extensions_and_from_first() {
  // Trailing ORDER BY + LIMIT on parenthesized UNION
  let pool = OreqlStringPool::new("(SELECT 1) UNION (SELECT 2) ORDER BY 1 LIMIT 5 OFFSET 1");
  let mut ctx = ParserContext::new(&pool);
  TestBaseDialect::parse_statement(&mut ctx);
  assert!(
    ctx.diagnostics.is_empty(),
    "{:?}",
    ctx.diagnostics
  );
  let tree = ctx.builder.finish();
  let union_expr = UnionExpression::cast(tree.root()).unwrap();
  assert!(union_expr.order_by_clause().is_some());
  assert!(union_expr.limit_clause().is_some());
  assert!(union_expr.offset_clause().is_some());

  // Set-operation `EXCEPT` without FROM must not be misparsed as `* EXCEPT (cols)`
  for sql in ["SELECT 1 EXCEPT SELECT 2", "SELECT 1 EXCEPT (SELECT 2)"] {
    let pool = OreqlStringPool::new(sql);
    let mut ctx = ParserContext::new(&pool);
    TestBaseDialect::parse_statement(&mut ctx);
    assert!(
      ctx.diagnostics.is_empty(),
      "{sql}: {:?}",
      ctx.diagnostics
    );
    let tree = ctx.builder.finish();
    let except_expr = ExceptExpression::cast(tree.root()).unwrap();
    assert!(except_expr.left().is_some(), "{sql}");
    assert!(except_expr.right().is_some(), "{sql}");
  }

  // DISTINCT ON (...) + TOP n PERCENT WITH TIES
  let pool = OreqlStringPool::new("SELECT DISTINCT ON (a, b) TOP 10 PERCENT WITH TIES a, b FROM t");
  let mut ctx = ParserContext::new(&pool);
  TestBaseDialect::parse_statement(&mut ctx);
  assert!(
    ctx.diagnostics.is_empty(),
    "{:?}",
    ctx.diagnostics
  );
  let tree = ctx.builder.finish();
  let statement = SelectStatement::cast(tree.root()).unwrap();
  let select_clause = statement.select_clause().unwrap();
  assert_eq!(
    select_clause
      .set_quantifier()
      .unwrap()
      .on_expressions()
      .count(),
    2
  );
  let top = select_clause.top_clause().unwrap();
  assert!(top.count().is_some());
  assert!(top.percent().is_some());
  assert!(top.with_ties().is_some());

  // SELECT * EXCEPT (a, b) REPLACE (c + 1 AS c)
  let pool = OreqlStringPool::new("SELECT * EXCEPT (a, b) REPLACE (c + 1 AS c) FROM t");
  let mut ctx = ParserContext::new(&pool);
  TestBaseDialect::parse_statement(&mut ctx);
  assert!(
    ctx.diagnostics.is_empty(),
    "{:?}",
    ctx.diagnostics
  );
  let tree = ctx.builder.finish();
  let statement = SelectStatement::cast(tree.root()).unwrap();
  let select_clause = statement.select_clause().unwrap();
  let replace_node = select_clause
    .expressions()
    .find_map(|expr| SelectReplaceClause::cast(expr.syntax()))
    .unwrap();
  assert_eq!(replace_node.expressions().count(), 1);
  let except_node = SelectExceptClause::cast(replace_node.expression().unwrap().syntax()).unwrap();
  assert_eq!(except_node.columns().count(), 2);

  // Snowflake `SELECT * EXCLUDE col`
  let pool = OreqlStringPool::new("SELECT * EXCLUDE secret FROM t");
  let mut ctx = ParserContext::new(&pool);
  TestBaseDialect::parse_statement(&mut ctx);
  assert!(
    ctx.diagnostics.is_empty(),
    "{:?}",
    ctx.diagnostics
  );
  let tree = ctx.builder.finish();
  let statement = SelectStatement::cast(tree.root()).unwrap();
  let except_node = statement
    .select_clause()
    .unwrap()
    .expressions()
    .find_map(|expr| SelectExceptClause::cast(expr.syntax()))
    .unwrap();
  assert_eq!(except_node.columns().count(), 1);

  // DuckDB FROM-first queries (with and without explicit SELECT)
  let pool = OreqlStringPool::new("FROM users WHERE active = true SELECT id, name");
  let mut ctx = ParserContext::new(&pool);
  TestBaseDialect::parse_statement(&mut ctx);
  assert!(
    ctx.diagnostics.is_empty(),
    "{:?}",
    ctx.diagnostics
  );
  let tree = ctx.builder.finish();
  let statement = SelectStatement::cast(tree.root()).unwrap();
  assert!(statement.from_clause().is_some());
  assert!(statement.where_clause().is_some());

  let pool = OreqlStringPool::new("FROM users SELECT id, name WHERE active = true");
  let mut ctx = ParserContext::new(&pool);
  TestBaseDialect::parse_statement(&mut ctx);
  assert!(
    ctx.diagnostics.is_empty(),
    "{:?}",
    ctx.diagnostics
  );
  let tree = ctx.builder.finish();
  let statement = SelectStatement::cast(tree.root()).unwrap();
  assert!(statement.from_clause().is_some());
  assert!(statement.select_clause().is_some());
  assert!(statement.where_clause().is_some());

  let pool = OreqlStringPool::new("FROM users WHERE active = true LIMIT 10");
  let mut ctx = ParserContext::new(&pool);
  TestBaseDialect::parse_statement(&mut ctx);
  assert!(
    ctx.diagnostics.is_empty(),
    "{:?}",
    ctx.diagnostics
  );
  let tree = ctx.builder.finish();
  let statement = SelectStatement::cast(tree.root()).unwrap();
  assert!(statement.from_clause().is_some());
  assert!(statement.select_clause().is_none());
  assert!(statement.where_clause().is_some());
  assert!(statement.limit_clause().is_some());
}

/// Table expression prefixes and postfixes: LATERAL, UNNEST, TABLESAMPLE, PIVOT, UNPIVOT
#[test]
fn select_table_expression_prefixes_and_postfixes() {
  // LATERAL (SELECT ...) + UNNEST(...)
  let pool = OreqlStringPool::new(
    "SELECT * FROM users u JOIN LATERAL (SELECT 1) AS sub ON true, UNNEST(u.tags) AS tag",
  );
  let mut ctx = ParserContext::new(&pool);
  TestBaseDialect::parse_statement(&mut ctx);
  assert!(
    ctx.diagnostics.is_empty(),
    "{:?}",
    ctx.diagnostics
  );
  let tree = ctx.builder.finish();
  let statement = SelectStatement::cast(tree.root()).unwrap();
  let tables: Vec<_> = statement.from_clause().unwrap().tables().collect();
  assert_eq!(tables.len(), 2);
  let join = JoinExpression::cast(tables[0].syntax()).unwrap();
  let right_alias = TableAliasExpression::cast(join.right().unwrap().syntax()).unwrap();
  let lateral = LateralExpression::cast(right_alias.table().unwrap().syntax()).unwrap();
  assert!(lateral.subquery().is_some());
  let unnest_alias = TableAliasExpression::cast(tables[1].syntax()).unwrap();
  let unnest = UnnestExpression::cast(unnest_alias.table().unwrap().syntax()).unwrap();
  assert!(unnest.operand().is_some());

  // TABLESAMPLE BERNOULLI (10 PERCENT)
  let pool = OreqlStringPool::new("SELECT * FROM events TABLESAMPLE BERNOULLI (10 PERCENT) AS e");
  let mut ctx = ParserContext::new(&pool);
  TestBaseDialect::parse_statement(&mut ctx);
  assert!(
    ctx.diagnostics.is_empty(),
    "{:?}",
    ctx.diagnostics
  );
  let tree = ctx.builder.finish();
  let statement = SelectStatement::cast(tree.root()).unwrap();
  let alias = statement
    .from_clause()
    .unwrap()
    .tables()
    .find_map(|table| TableAliasExpression::cast(table.syntax()))
    .unwrap();
  let sample = TableSampleExpression::cast(alias.table().unwrap().syntax()).unwrap();
  assert!(sample.table().is_some());
  let sample_clause = sample.table_sample_clause().unwrap();
  assert!(sample_clause.method().is_some());
  assert!(sample_clause.size().is_some());
  assert!(sample_clause.unit().is_some());

  // PIVOT and UNPIVOT
  let pool =
    OreqlStringPool::new("SELECT * FROM sales PIVOT (SUM(amount) FOR quarter IN (1, 2)) AS p");
  let mut ctx = ParserContext::new(&pool);
  TestBaseDialect::parse_statement(&mut ctx);
  assert!(
    ctx.diagnostics.is_empty(),
    "{:?}",
    ctx.diagnostics
  );
  let tree = ctx.builder.finish();
  let statement = SelectStatement::cast(tree.root()).unwrap();
  let alias = statement
    .from_clause()
    .unwrap()
    .tables()
    .find_map(|table| TableAliasExpression::cast(table.syntax()))
    .unwrap();
  let pivot = PivotExpression::cast(alias.table().unwrap().syntax()).unwrap();
  assert!(pivot.table().is_some());
  let pivot_clause = pivot.pivot_clause().unwrap();
  assert!(pivot_clause.aggregate().is_some());
  assert!(pivot_clause.for_expression().is_some());

  let pool = OreqlStringPool::new("SELECT * FROM metrics UNPIVOT (val FOR col IN (a, b)) AS u");
  let mut ctx = ParserContext::new(&pool);
  TestBaseDialect::parse_statement(&mut ctx);
  assert!(
    ctx.diagnostics.is_empty(),
    "{:?}",
    ctx.diagnostics
  );
  let tree = ctx.builder.finish();
  let statement = SelectStatement::cast(tree.root()).unwrap();
  let alias = statement
    .from_clause()
    .unwrap()
    .tables()
    .find_map(|table| TableAliasExpression::cast(table.syntax()))
    .unwrap();
  let unpivot = UnpivotExpression::cast(alias.table().unwrap().syntax()).unwrap();
  assert!(unpivot.table().is_some());
  let unpivot_clause = unpivot.unpivot_clause().unwrap();
  assert!(unpivot_clause.value().is_some());
  assert!(unpivot_clause.for_expression().is_some());
}

/// Subquery in FROM: `(SELECT 1) AS sub` with star
#[test]
fn select_subquery_in_from() {
  assert_tree!(
    "SELECT * FROM (SELECT 1) AS sub",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (StarExpression
      (Whitespace " ")
      (Star "*")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableAliasExpression
      (SubqueryExpression
        (Whitespace " ")
        (LParen "(")
        (SelectStatement
          (SelectClause
            (KeywordSelect "SELECT")
            (NumberLiteral
              (Whitespace " ")
              (Number "1"))))
        (RParen ")"))
      (Whitespace " ")
      (KeywordAs "AS")
      (Whitespace " ")
      (Identifier "sub"))))"#
  );
}

/// LATERAL subquery join via comma
#[test]
fn select_lateral_join() {
  assert_tree!(
    "SELECT * FROM t, LATERAL (SELECT 1) AS sub",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (StarExpression
      (Whitespace " ")
      (Star "*")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableReference
      (Whitespace " ")
      (Identifier "t"))
    (Comma ",")
    (TableAliasExpression
      (LateralExpression
        (Whitespace " ")
        (KeywordLateral "LATERAL")
        (SubqueryExpression
          (Whitespace " ")
          (LParen "(")
          (SelectStatement
            (SelectClause
              (KeywordSelect "SELECT")
              (NumberLiteral
                (Whitespace " ")
                (Number "1"))))
          (RParen ")")))
      (Whitespace " ")
      (KeywordAs "AS")
      (Whitespace " ")
      (Identifier "sub"))))"#
  );
}

/// Window function with OVER clause containing PARTITION BY and ORDER BY
#[test]
fn select_window_function() {
  assert_tree!(
    "SELECT ROW_NUMBER() OVER (PARTITION BY a ORDER BY b) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (WindowFunctionCall
      (FunctionCall
        (ColumnReference
          (Whitespace " ")
          (Identifier "ROW_NUMBER"))
        (LParen "(")
        (RParen ")"))
      (Whitespace " ")
      (KeywordOver "OVER")
      (WindowSpecification
        (Whitespace " ")
        (LParen "(")
        (PartitionByClause
          (KeywordPartitionBy "PARTITION BY")
          (ColumnReference
            (Whitespace " ")
            (Identifier "a")))
        (OrderByClause
          (Whitespace " ")
          (KeywordOrderBy "ORDER BY")
          (OrderedExpression
            (ColumnReference
              (Whitespace " ")
              (Identifier "b"))))
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableReference
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

#[test]
fn fetch_clause_sql2008_variants_and_diagnostics() {
  assert_tree!(
    "SELECT a FROM t FETCH FIRST ROW ONLY",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (ColumnReference
      (Whitespace " ")
      (Identifier "a")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableReference
      (Whitespace " ")
      (Identifier "t")))
  (FetchClause
    (Whitespace " ")
    (KeywordFetch "FETCH")
    (Whitespace " ")
    (KeywordFirst "FIRST")
    (Whitespace " ")
    (KeywordRow "ROW")
    (Whitespace " ")
    (KeywordOnly "ONLY")))"#
  );

  assert_tree!(
    "SELECT a FROM t FETCH NEXT 5 PERCENT ROWS WITH TIES",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (ColumnReference
      (Whitespace " ")
      (Identifier "a")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableReference
      (Whitespace " ")
      (Identifier "t")))
  (FetchClause
    (Whitespace " ")
    (KeywordFetch "FETCH")
    (Whitespace " ")
    (KeywordNext "NEXT")
    (NumberLiteral
      (Whitespace " ")
      (Number "5"))
    (Whitespace " ")
    (KeywordPercent "PERCENT")
    (Whitespace " ")
    (KeywordRows "ROWS")
    (Whitespace " ")
    (KeywordWith "WITH")
    (Whitespace " ")
    (KeywordTies "TIES")))"#
  );

  let pool = OreqlStringPool::new("SELECT a FROM t FETCH 5 ROWS ONLY");
  let mut ctx = ParserContext::new(&pool);
  TestBaseDialect::parse_statement(&mut ctx);
  assert_eq!(
    ctx
      .diagnostics
      .iter()
      .map(|diag| &diag.kind)
      .collect::<Vec<_>>(),
    vec![&OreqlDiagnosticKind::ExpectedOneOf {
      expected: "FIRST or NEXT",
    }]
  );
}

#[test]
fn select_into_clause_parses_without_errors() {
  let pool = OreqlStringPool::new("SELECT a INTO TEMPORARY TABLE t2 FROM t");
  let mut ctx = ParserContext::new(&pool);
  TestBaseDialect::parse_statement(&mut ctx);
  assert!(
    ctx.diagnostics.is_empty(),
    "{:?}",
    ctx.diagnostics
  );
  let tree = ctx.builder.finish();
  let select = SelectStatement::cast(tree.root()).unwrap();
  assert!(select.into_clause().is_some());
  assert!(select.from_clause().is_some());
}
