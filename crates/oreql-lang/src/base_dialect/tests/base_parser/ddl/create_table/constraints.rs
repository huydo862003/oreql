use super::*;

use crate::base_dialect::context::ParserContext;
use crate::base_dialect::{
  DialectParser, DialectParserConfig, DialectTokenizerConfig, KeyConstraintConfig,
  KeyConstraintFeatures,
};
use crate::types::{
  OreqlDiagnosticKind, OreqlStringPool, SyntaxDispatchEntry, SyntaxDispatchTable,
};

#[test]
fn create_table_constraint_modifiers_and_diagnostics() {
  let pool = OreqlStringPool::new(
    "CREATE TABLE t (id INT PRIMARY KEY DESC ON CONFLICT ABORT VISIBLE OPTIONS (desc = 'id'), u INT REFERENCES users(id) MATCH FULL ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED, UNIQUE NULLS NOT DISTINCT (u) INCLUDE (id) NOT ENFORCED, CHECK (id > 0) NO INHERIT, EXCLUDE USING gist (id), FULLTEXT INDEX ft_idx ((id)) USING BTREE)",
  );
  let mut ctx = ParserContext::new(&pool);
  TestBaseDialect::parse_statement(&mut ctx);
  assert!(ctx.diagnostics.is_empty());

  let pool = OreqlStringPool::new(
    "CREATE TABLE t (a INT REFERENCES parent(id) ON CONFLICT ABORT, b INT REFERENCES parent(id) ON DELETE SET NULL (a, b) ON UPDATE SET DEFAULT (a))",
  );
  let mut ctx = ParserContext::new(&pool);
  TestBaseDialect::parse_statement(&mut ctx);
  assert!(ctx.diagnostics.is_empty());

  let pool = OreqlStringPool::new("CREATE TABLE t (PRIMARY KEY)");
  let mut ctx = ParserContext::new(&pool);
  TestBaseDialect::parse_statement(&mut ctx);
  assert_eq!(
    ctx.diagnostics.iter().map(|d| &d.kind).collect::<Vec<_>>(),
    vec![&OreqlDiagnosticKind::ExpectedToken { expected: "(" }]
  );

  let pool = OreqlStringPool::new("CREATE TABLE t (CONSTRAINT c1)");
  let mut ctx = ParserContext::new(&pool);
  TestBaseDialect::parse_statement(&mut ctx);
  assert_eq!(
    ctx.diagnostics.iter().map(|d| &d.kind).collect::<Vec<_>>(),
    vec![&OreqlDiagnosticKind::UnexpectedToken]
  );
}

#[test]
fn create_table_handler_feature_flags_tune_dialect_behavior() {
  struct MinimalKeyDialect;
  impl DialectParser for MinimalKeyDialect {
    fn tokenizer_config() -> &'static DialectTokenizerConfig<Self> {
      static CONFIG: std::sync::LazyLock<DialectTokenizerConfig<MinimalKeyDialect>> =
        std::sync::LazyLock::new(DialectTokenizerConfig::default);
      &CONFIG
    }
    fn parser_config() -> &'static DialectParserConfig<Self> {
      static CONFIG: std::sync::OnceLock<DialectParserConfig<MinimalKeyDialect>> =
        std::sync::OnceLock::new();
      CONFIG.get_or_init(|| {
        let mut config = DialectParserConfig::<Self>::default();
        config.table_constraints = SyntaxDispatchTable::from_entries(&[(
          &[crate::OreqlSyntaxKind::KeywordPrimaryKey],
          SyntaxDispatchEntry::handler(1, |context| {
            context.parse_table_primary_key_constraint::<Self>(&KeyConstraintConfig {
              constraint_modifiers: None,
              features: KeyConstraintFeatures::NONE,
            })
          }),
        )]);
        config
      })
    }
  }

  let pool = OreqlStringPool::new("CREATE TABLE t (id INT, PRIMARY KEY (id))");
  let mut ctx = ParserContext::new(&pool);
  MinimalKeyDialect::parse_statement(&mut ctx);
  assert!(ctx.diagnostics.is_empty());

  let pool = OreqlStringPool::new("CREATE TABLE t (id INT, PRIMARY KEY (id) INCLUDE (name))");
  let mut ctx = ParserContext::new(&pool);
  MinimalKeyDialect::parse_statement(&mut ctx);
  assert_eq!(
    ctx.diagnostics.iter().map(|d| &d.kind).collect::<Vec<_>>(),
    vec![&OreqlDiagnosticKind::UnexpectedToken]
  );
}
