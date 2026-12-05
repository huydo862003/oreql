use crate::base_dialect::DialectParser;
use crate::base_dialect::context::ParserContext;
use crate::tests::utils::TestBaseDialect;
use crate::types::{AstNode, BinaryExpression, DeleteStatement, OreqlStringPool};
use crate::{OreqlDiagnostic, OreqlSyntaxTree, assert_tree};

fn parse_delete(sql: &str) -> (OreqlSyntaxTree, Vec<OreqlDiagnostic>) {
  let pool = OreqlStringPool::new(sql);
  let mut ctx = ParserContext::new(&pool);
  TestBaseDialect::parse_statement(&mut ctx);
  (ctx.builder.finish(), ctx.diagnostics)
}

#[test]
fn delete_tree_snapshot() {
  assert_tree!(
    "DELETE FROM users WHERE id = 1",
    r#"(DeleteStatement
  (KeywordDelete "DELETE")
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableReference
      (Whitespace " ")
      (Identifier "users")))
  (WhereClause
    (Whitespace " ")
    (KeywordWhere "WHERE")
    (BinaryExpression
      (ColumnReference
        (Whitespace " ")
        (Identifier "id"))
      (Operator
        (Whitespace " ")
        (Eq "="))
      (NumberLiteral
        (Whitespace " ")
        (Number "1")))))"#
  );
}

#[test]
fn delete_basic_with_where() {
  let (tree, diagnostics) = parse_delete("DELETE FROM users WHERE id = 1");
  assert!(
    diagnostics.is_empty(),
    "diagnostics: {diagnostics:?}"
  );
  let statement = DeleteStatement::cast(tree.root()).unwrap();
  assert_eq!(
    statement.from_clause().unwrap().tables().count(),
    1
  );
  let where_cond = statement.where_clause().unwrap().condition().unwrap();
  assert!(BinaryExpression::cast(where_cond.syntax()).is_some());
}

#[test]
fn delete_postgres_only_using_returning() {
  let (tree, diagnostics) = parse_delete(
    "DELETE FROM ONLY users AS u USING inactive_users i WHERE u.id = i.id RETURNING u.id",
  );
  assert!(
    diagnostics.is_empty(),
    "diagnostics: {diagnostics:?}"
  );
  let statement = DeleteStatement::cast(tree.root()).unwrap();
  assert!(statement.from_clause().is_some());
  assert_eq!(
    statement.using_clause().unwrap().tables().count(),
    1
  );
  assert!(statement.where_clause().is_some());
  assert_eq!(
    statement.returning_clause().unwrap().expressions().count(),
    1
  );
}

#[test]
fn delete_mysql_order_limit_and_multi_table() {
  let (tree, diagnostics) =
    parse_delete("DELETE IGNORE FROM logs WHERE created_at < 100 ORDER BY id ASC LIMIT 50");
  assert!(
    diagnostics.is_empty(),
    "diagnostics: {diagnostics:?}"
  );
  let statement = DeleteStatement::cast(tree.root()).unwrap();
  assert!(statement.from_clause().is_some());
  assert!(statement.where_clause().is_some());
  assert!(statement.order_by_clause().is_some());
  assert!(statement.limit_clause().is_some());

  let (tree, diagnostics) =
    parse_delete("DELETE t1, t2 FROM t1 JOIN t2 ON t1.id = t2.id WHERE t1.active = false");
  assert!(
    diagnostics.is_empty(),
    "diagnostics: {diagnostics:?}"
  );
  let statement = DeleteStatement::cast(tree.root()).unwrap();
  assert_eq!(statement.tables().count(), 2);
  assert!(statement.from_clause().is_some());
  assert!(statement.where_clause().is_some());
}

#[test]
fn delete_without_from_keyword() {
  let (tree, diagnostics) = parse_delete("DELETE users WHERE id = 1");
  assert!(
    diagnostics.is_empty(),
    "diagnostics: {diagnostics:?}"
  );
  let statement = DeleteStatement::cast(tree.root()).unwrap();
  assert_eq!(statement.tables().count(), 1);
  assert!(statement.from_clause().is_none());
  assert!(statement.where_clause().is_some());
}

#[test]
fn delete_with_cte() {
  let (tree, diagnostics) = parse_delete(
    "WITH expired AS (SELECT id FROM sessions WHERE active = false) DELETE FROM sessions USING expired WHERE sessions.id = expired.id RETURNING *",
  );
  assert!(
    diagnostics.is_empty(),
    "diagnostics: {diagnostics:?}"
  );
  let statement = DeleteStatement::cast(tree.root()).unwrap();
  assert_eq!(
    statement.with_clause().unwrap().ctes().count(),
    1
  );
  assert!(statement.from_clause().is_some());
  assert!(statement.using_clause().is_some());
  assert!(statement.where_clause().is_some());
  assert!(statement.returning_clause().is_some());
}

#[test]
fn delete_sql_server_output_clause() {
  let (tree, diagnostics) =
    parse_delete("DELETE FROM users OUTPUT DELETED.id INTO deleted_ids (id) WHERE active = false");
  assert!(
    diagnostics.is_empty(),
    "diagnostics: {diagnostics:?}"
  );
  let statement = DeleteStatement::cast(tree.root()).unwrap();
  let output = statement.output_clause().unwrap();
  assert_eq!(output.expressions().count(), 1);
  assert!(output.into_clause().is_some());
  assert!(statement.where_clause().is_some());
}
