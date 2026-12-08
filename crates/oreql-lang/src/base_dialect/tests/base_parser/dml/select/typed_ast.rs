use super::*;

use crate::base_dialect::DialectParser;
use crate::base_dialect::context::ParserContext;
use crate::types::{
  AstNode, ExceptExpression, JoinExpression, JoinOnClause, JoinUsingClause, LateralExpression,
  OreqlStringPool, PivotExpression, SelectExceptClause, SelectReplaceClause, SelectStatement,
  TableAliasExpression, TableSampleExpression, UnionExpression, UnnestExpression,
  UnpivotExpression,
};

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
