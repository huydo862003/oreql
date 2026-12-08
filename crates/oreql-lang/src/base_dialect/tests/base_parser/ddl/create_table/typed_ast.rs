use super::*;

use crate::base_dialect::context::ParserContext;
use crate::base_dialect::{DialectParser, DialectParserConfig, DialectTokenizerConfig};
use crate::tests::utils::render_sexpr;
use crate::types::{
  AstNode, CharacterSetProperty, CreateTableStatement, ExcludeConstraint, NotNullConstraint,
  OreqlStringPool, OreqlSyntaxKind, PartitionBoundProperty, PrimaryKeyConstraint,
  ReferencesConstraint, TablePropertyGroup, UniqueConstraint, UsingProperty,
};

#[test]
fn create_table_as_parenthesized_query() {
  struct StubQueryDialect;
  impl DialectParser for StubQueryDialect {
    fn tokenizer_config() -> &'static DialectTokenizerConfig<Self> {
      static CONFIG: std::sync::LazyLock<DialectTokenizerConfig<StubQueryDialect>> =
        std::sync::LazyLock::new(DialectTokenizerConfig::default);
      &CONFIG
    }
    fn parser_config() -> &'static DialectParserConfig<Self> {
      static CONFIG: std::sync::LazyLock<DialectParserConfig<StubQueryDialect>> =
        std::sync::LazyLock::new(DialectParserConfig::default);
      &CONFIG
    }
    fn parse_dml_query_statement(context: &mut ParserContext<'_>) {
      context.builder.start_node();
      let mut depth = 0usize;
      while !matches!(
        context.next_significant_kind::<Self>(),
        OreqlSyntaxKind::Semicolon
          | OreqlSyntaxKind::CustomStatementDelimiter
          | OreqlSyntaxKind::Eof
      ) {
        let kind = context.next_significant_kind::<Self>();
        if depth == 0 && kind == OreqlSyntaxKind::KeywordWith {
          break;
        }
        if kind == OreqlSyntaxKind::LParen {
          depth += 1;
        } else if kind == OreqlSyntaxKind::RParen {
          depth = depth.saturating_sub(1);
        }
        context.eat_next_significant_token::<Self>();
        if depth == 0 && kind == OreqlSyntaxKind::RParen {
          break;
        }
      }
      context
        .builder
        .finish_node(OreqlSyntaxKind::SelectStatement);
    }
  }

  let parse_with_stub = |sql: &str| {
    let pool = OreqlStringPool::new(sql);
    let mut ctx = ParserContext::new(&pool);
    StubQueryDialect::parse_statement(&mut ctx);
    let tree = ctx.builder.finish();
    let diags: Vec<_> = ctx.diagnostics.into_iter().map(|d| d.kind).collect();
    (
      render_sexpr(tree.root(), &pool, 0),
      diags,
    )
  };

  let (tree, diags) = parse_with_stub("CREATE TABLE t AS (SELECT 1) WITH NO DATA");
  assert!(diags.is_empty());
  assert_eq!(
    tree,
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (KeywordAs "AS")
  (SelectStatement
    (Whitespace " ")
    (LParen "(")
    (KeywordSelect "SELECT")
    (Whitespace " ")
    (Number "1")
    (RParen ")"))
  (Whitespace " ")
  (KeywordWith "WITH")
  (Whitespace " ")
  (KeywordNo "NO")
  (Whitespace " ")
  (KeywordData "DATA"))"#
  );

  let (tree, diags) = parse_with_stub("CREATE TABLE t (SELECT 1)");
  assert!(diags.is_empty());
  assert_eq!(
    tree,
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (SelectStatement
    (Whitespace " ")
    (LParen "(")
    (KeywordSelect "SELECT")
    (Whitespace " ")
    (Number "1")
    (RParen ")")))"#
  );

  let (tree, diags) = parse_with_stub("CREATE TABLE t (a, b) AS (SELECT 1, 2)");
  assert!(diags.is_empty());
  assert_eq!(
    tree,
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "a"))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "b"))
  (RParen ")")
  (Whitespace " ")
  (KeywordAs "AS")
  (SelectStatement
    (Whitespace " ")
    (LParen "(")
    (KeywordSelect "SELECT")
    (Whitespace " ")
    (Number "1")
    (Comma ",")
    (Whitespace " ")
    (Number "2")
    (RParen ")")))"#
  );
}

#[test]
fn create_table_typed_ast_fields() {
  let pool = OreqlStringPool::new(
    "CREATE SHARED FOREIGN TABLE IF NOT EXISTS my_table (id INT NOT NULL, name VARCHAR(50), PRIMARY KEY (id), INDEX idx_name (name)) ENGINE = InnoDB COMMENT 'test'",
  );
  let mut ctx = ParserContext::new(&pool);
  TestBaseDialect::parse_statement(&mut ctx);
  assert!(ctx.diagnostics.is_empty());
  let tree = ctx.builder.finish();
  let statement = CreateTableStatement::cast(tree.root()).unwrap();
  assert!(statement.persistence().is_some());
  assert!(statement.scope().is_some());
  assert!(statement.if_not_exists().is_some());
  assert!(statement.table().is_some());
  assert_eq!(statement.columns().count(), 2);
  assert_eq!(statement.constraints().count(), 1);
  assert_eq!(statement.indexes().count(), 1);
  assert_eq!(statement.properties().count(), 2);
  assert!(statement.table_of().is_none());
  assert!(statement.partition_of().is_none());

  let pool =
    OreqlStringPool::new("CREATE TABLE my_db.emp OF my_schema.emp_type (id INT, PRIMARY KEY (id))");
  let mut ctx = ParserContext::new(&pool);
  TestBaseDialect::parse_statement(&mut ctx);
  assert!(ctx.diagnostics.is_empty());
  let tree = ctx.builder.finish();
  let statement = CreateTableStatement::cast(tree.root()).unwrap();
  assert_eq!(
    statement.table().unwrap().parts().count(),
    2
  );
  let table_of = statement.table_of().unwrap();
  assert_eq!(
    table_of.type_name().unwrap().parts().count(),
    2
  );
  let column = statement.columns().next().unwrap();
  assert_eq!(
    column.data_type().unwrap().parts().count(),
    1
  );
  assert_eq!(statement.columns().count(), 1);
  assert_eq!(statement.constraints().count(), 1);

  let pool = OreqlStringPool::new(
    "CREATE TABLE sales_2025 PARTITION OF sales (id INT, CHECK (id > 0)) FOR VALUES FROM (1) TO (10)",
  );
  let mut ctx = ParserContext::new(&pool);
  TestBaseDialect::parse_statement(&mut ctx);
  assert!(ctx.diagnostics.is_empty());
  let tree = ctx.builder.finish();
  let statement = CreateTableStatement::cast(tree.root()).unwrap();
  let partition_of = statement.partition_of().unwrap();
  assert!(partition_of.parent().is_some());
  assert_eq!(statement.columns().count(), 1);
  assert_eq!(statement.constraints().count(), 1);
  assert_eq!(statement.properties().count(), 1);

  let pool = OreqlStringPool::new("CREATE TABLE sales_default PARTITION OF sales DEFAULT");
  let mut ctx = ParserContext::new(&pool);
  TestBaseDialect::parse_statement(&mut ctx);
  assert!(ctx.diagnostics.is_empty());
  let tree = ctx.builder.finish();
  let statement = CreateTableStatement::cast(tree.root()).unwrap();
  let partition_of = statement.partition_of().unwrap();
  assert!(partition_of.parent().is_some());
  assert_eq!(statement.properties().count(), 1);

  let pool = OreqlStringPool::new("CREATE TABLE t DEEP CLONE src");
  let mut ctx = ParserContext::new(&pool);
  TestBaseDialect::parse_statement(&mut ctx);
  assert!(ctx.diagnostics.is_empty());
  let tree = ctx.builder.finish();
  let statement = CreateTableStatement::cast(tree.root()).unwrap();
  let table_copy = statement.table_copy().unwrap();
  assert!(table_copy.table().is_some());

  let pool = OreqlStringPool::new("CREATE TABLE t SHALLOW CLONE src");
  let mut ctx = ParserContext::new(&pool);
  TestBaseDialect::parse_statement(&mut ctx);
  assert!(ctx.diagnostics.is_empty());
  let tree = ctx.builder.finish();
  let statement = CreateTableStatement::cast(tree.root()).unwrap();
  let table_copy = statement.table_copy().unwrap();
  assert!(table_copy.table().is_some());

  struct StubQueryDialect;
  impl DialectParser for StubQueryDialect {
    fn tokenizer_config() -> &'static DialectTokenizerConfig<Self> {
      static CONFIG: std::sync::LazyLock<DialectTokenizerConfig<StubQueryDialect>> =
        std::sync::LazyLock::new(DialectTokenizerConfig::default);
      &CONFIG
    }
    fn parser_config() -> &'static DialectParserConfig<Self> {
      static CONFIG: std::sync::LazyLock<DialectParserConfig<StubQueryDialect>> =
        std::sync::LazyLock::new(DialectParserConfig::default);
      &CONFIG
    }
    fn parse_select(context: &mut ParserContext<'_>) {
      context.builder.start_node();
      context.eat_next_significant_token::<Self>(); // SELECT
      context.eat_next_significant_token::<Self>(); // 1
      context
        .builder
        .finish_node(OreqlSyntaxKind::SelectStatement);
    }
  }
  let pool = OreqlStringPool::new("CREATE TABLE t AS SELECT 1");
  let mut ctx = ParserContext::new(&pool);
  StubQueryDialect::parse_statement(&mut ctx);
  assert!(ctx.diagnostics.is_empty());
  let tree = ctx.builder.finish();
  let statement = CreateTableStatement::cast(tree.root()).unwrap();
  assert!(statement.as_query().is_some());

  let pool = OreqlStringPool::new(
    "CREATE TABLE t (id INT OPTIONS (desc = 'id'), EXCLUDE USING gist (id)) DEFAULT CHARACTER SET = utf8mb4 USING heap",
  );
  let mut ctx = ParserContext::new(&pool);
  TestBaseDialect::parse_statement(&mut ctx);
  assert!(ctx.diagnostics.is_empty());
  let tree = ctx.builder.finish();
  let statement = CreateTableStatement::cast(tree.root()).unwrap();
  let column = statement.columns().next().unwrap();
  assert_eq!(column.constraints().count(), 1);
  let exclude = statement
    .constraints()
    .find_map(|constraint| ExcludeConstraint::cast(constraint.syntax()))
    .unwrap();
  assert!(exclude.method().is_some());
  let properties: Vec<TablePropertyGroup> = statement.properties().collect();
  assert_eq!(properties.len(), 2);
  let charset = CharacterSetProperty::cast(properties[0].syntax()).unwrap();
  assert!(charset.name().is_some());
  let using = UsingProperty::cast(properties[1].syntax()).unwrap();
  assert!(using.name().is_some());

  let pool = OreqlStringPool::new("CREATE TABLE p PARTITION OF parent DEFAULT");
  let mut ctx = ParserContext::new(&pool);
  TestBaseDialect::parse_statement(&mut ctx);
  assert!(ctx.diagnostics.is_empty());
  let tree = ctx.builder.finish();
  let statement = CreateTableStatement::cast(tree.root()).unwrap();
  let bound = statement
    .properties()
    .find_map(|property| PartitionBoundProperty::cast(property.syntax()))
    .unwrap();
  assert!(bound.kind().is_some());

  let pool = OreqlStringPool::new(
    "CREATE TABLE t (id INT CONSTRAINT nn_id NOT NULL, CONSTRAINT pk_t PRIMARY KEY (id), UNIQUE uq_id (id))",
  );
  let mut ctx = ParserContext::new(&pool);
  TestBaseDialect::parse_statement(&mut ctx);
  assert!(ctx.diagnostics.is_empty());
  let tree = ctx.builder.finish();
  let statement = CreateTableStatement::cast(tree.root()).unwrap();
  let column = statement.columns().next().unwrap();
  let not_null = column
    .constraints()
    .find_map(|constraint| NotNullConstraint::cast(constraint.syntax()))
    .unwrap();
  assert!(not_null.constraint_name().unwrap().name().is_some());

  let primary_key = statement
    .constraints()
    .find_map(|constraint| PrimaryKeyConstraint::cast(constraint.syntax()))
    .unwrap();
  assert!(primary_key.constraint_name().unwrap().name().is_some());
  assert_eq!(primary_key.columns().count(), 1);

  let unique = statement
    .constraints()
    .find_map(|constraint| UniqueConstraint::cast(constraint.syntax()))
    .unwrap();
  assert!(unique.constraint_name().unwrap().name().is_some());
  assert_eq!(unique.columns().count(), 1);

  let pool = OreqlStringPool::new(
    "CREATE TABLE t (a INT REFERENCES parent(id) ON DELETE CASCADE ON UPDATE RESTRICT)",
  );
  let mut ctx = ParserContext::new(&pool);
  TestBaseDialect::parse_statement(&mut ctx);
  assert!(ctx.diagnostics.is_empty());
  let tree = ctx.builder.finish();
  let statement = CreateTableStatement::cast(tree.root()).unwrap();
  let column = statement.columns().next().unwrap();
  let references = column
    .constraints()
    .find_map(|constraint| ReferencesConstraint::cast(constraint.syntax()))
    .unwrap();
  assert!(references.table().is_some());
  assert_eq!(references.columns().count(), 1);
  assert!(references.on_delete().unwrap().action().is_some());
  assert!(references.on_update().unwrap().action().is_some());
}
