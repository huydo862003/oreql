use super::*;

use crate::base_dialect::DialectParser;
use crate::base_dialect::context::ParserContext;
use crate::types::{AstNode, OreqlStringPool, SelectStatement};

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
