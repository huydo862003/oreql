use crate::base_dialect::DialectParser;
use crate::base_dialect::context::ParserContext;
use crate::tests::utils::TestBaseDialect;
use crate::types::{
  AstNode, BinaryExpression, OreqlDiagnosticKind, OreqlStringPool, UpdateStatement,
};
use crate::{OreqlDiagnostic, OreqlSyntaxTree, assert_tree};

fn parse_update(sql: &str) -> (OreqlSyntaxTree, Vec<OreqlDiagnostic>) {
  let pool = OreqlStringPool::new(sql);
  let mut ctx = ParserContext::new(&pool);
  TestBaseDialect::parse_statement(&mut ctx);
  (ctx.builder.finish(), ctx.diagnostics)
}

#[test]
fn update_tree_snapshot() {
  assert_tree!(
    "UPDATE users SET age = 20 WHERE id = 1",
    r#"(UpdateStatement
  (KeywordUpdate "UPDATE")
  (TableReference
    (Whitespace " ")
    (Identifier "users"))
  (SetClause
    (Whitespace " ")
    (KeywordSet "SET")
    (BinaryExpression
      (ColumnReference
        (Whitespace " ")
        (Identifier "age"))
      (Operator
        (Whitespace " ")
        (Eq "="))
      (NumberLiteral
        (Whitespace " ")
        (Number "20"))))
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
fn update_basic_with_where() {
  let (tree, diagnostics) =
    parse_update("UPDATE users SET name = 'bob', age = age + 1 WHERE id = 10");
  assert!(
    diagnostics.is_empty(),
    "diagnostics: {diagnostics:?}"
  );
  let statement = UpdateStatement::cast(tree.root()).unwrap();
  assert!(statement.table().is_some());
  let assignments: Vec<_> = statement.set_clause().unwrap().assignments().collect();
  assert_eq!(assignments.len(), 2);
  let age_assign = BinaryExpression::cast(assignments[1].syntax()).unwrap();
  assert!(BinaryExpression::cast(age_assign.right().unwrap().syntax()).is_some());
  assert!(statement.where_clause().unwrap().condition().is_some());
}

#[test]
fn update_postgres_only_alias_tuple_from_returning() {
  let (tree, diagnostics) = parse_update(
    "UPDATE ONLY users AS u SET (name, active) = ('bob', true) FROM staging s WHERE u.id = s.id RETURNING u.id, u.name AS updated_name",
  );
  assert!(
    diagnostics.is_empty(),
    "diagnostics: {diagnostics:?}"
  );
  let statement = UpdateStatement::cast(tree.root()).unwrap();
  assert!(statement.table().is_some());
  assert_eq!(
    statement.set_clause().unwrap().assignments().count(),
    1
  );
  assert!(statement.from_clause().is_some());
  assert!(statement.where_clause().is_some());
  assert_eq!(
    statement.returning_clause().unwrap().expressions().count(),
    2
  );
}

#[test]
fn update_mysql_join_order_limit_and_modifiers() {
  let (tree, diagnostics) = parse_update(
    "UPDATE IGNORE t1 JOIN t2 ON t1.id = t2.id SET t1.val = t2.val WHERE t2.active = true ORDER BY t1.id DESC LIMIT 5",
  );
  assert!(
    diagnostics.is_empty(),
    "diagnostics: {diagnostics:?}"
  );
  let statement = UpdateStatement::cast(tree.root()).unwrap();
  assert!(statement.table().is_some());
  assert_eq!(
    statement.set_clause().unwrap().assignments().count(),
    1
  );
  assert!(statement.where_clause().is_some());
  assert!(statement.order_by_clause().is_some());
  assert!(statement.limit_clause().is_some());

  let (tree, diagnostics) = parse_update("UPDATE OR REPLACE users SET name = 'bob' WHERE id = 1");
  assert!(
    diagnostics.is_empty(),
    "diagnostics: {diagnostics:?}"
  );
  assert!(UpdateStatement::cast(tree.root()).is_some());
}

#[test]
fn update_with_cte() {
  let (tree, diagnostics) = parse_update(
    "WITH active_ids AS (SELECT id FROM staging) UPDATE users SET active = true FROM active_ids WHERE users.id = active_ids.id RETURNING *",
  );
  assert!(
    diagnostics.is_empty(),
    "diagnostics: {diagnostics:?}"
  );
  let statement = UpdateStatement::cast(tree.root()).unwrap();
  assert_eq!(
    statement.with_clause().unwrap().ctes().count(),
    1
  );
  assert!(statement.set_clause().is_some());
  assert!(statement.from_clause().is_some());
  assert!(statement.where_clause().is_some());
  assert!(statement.returning_clause().is_some());
}

#[test]
fn update_missing_set_emits_diagnostic() {
  let (_tree, diagnostics) = parse_update("UPDATE users WHERE id = 1");
  assert_eq!(
    diagnostics.len(),
    1,
    "diagnostics: {diagnostics:?}"
  );
  assert_eq!(
    diagnostics[0].kind,
    OreqlDiagnosticKind::ExpectedToken { expected: "SET" }
  );
  assert_eq!(
    diagnostics[0].range.start_byte_offset,
    13
  );
  assert_eq!(diagnostics[0].range.end_byte_offset, 18);
}

#[test]
fn update_sql_server_output_clause() {
  let (tree, diagnostics) =
    parse_update("UPDATE users SET active = false OUTPUT DELETED.id, INSERTED.active WHERE id = 1");
  assert!(
    diagnostics.is_empty(),
    "diagnostics: {diagnostics:?}"
  );
  let statement = UpdateStatement::cast(tree.root()).unwrap();
  assert_eq!(
    statement.output_clause().unwrap().expressions().count(),
    2
  );
  assert!(statement.where_clause().is_some());
}
