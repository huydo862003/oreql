mod alter;
mod create;
mod drop;
mod truncate;
pub use create::{
  ColumnConstraintConfig, ColumnConstraintValue, ColumnGeneratedConstraintConfig,
  CreateTableConfig, CreateTableSchemaConfig, KeyConstraintConfig, KeyConstraintFeatures,
  PropertyEqMode, PropertyValueKind, TablePropertyConfig,
};

use crate::base_dialect::DialectParser;
use crate::base_dialect::context::ParserContext;
use crate::{OreqlDiagnosticKind, OreqlSyntaxKind};

/// Target reference shape parsed after a DDL/comment object keyword (shared by `DROP`, `ALTER`, `COMMENT ON`)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectTargetKind {
  /// Comma-separated table/view references (`DROP TABLE t1, t2`)
  TableList,
  /// Single table-style reference (`DROP INDEX idx`, `ALTER VIEW v`, `COMMENT ON TABLE t`)
  Table,
  /// Single schema reference (`DROP SCHEMA s`, `ALTER SCHEMA s`, `COMMENT ON SCHEMA s`)
  Schema,
  /// Single database reference (`DROP DATABASE db`, `ALTER DATABASE db`)
  Database,
  /// Single function/procedure reference (`DROP FUNCTION fn_name`, `COMMENT ON FUNCTION fn_name`)
  Function,
  /// Single type reference (`DROP TYPE my_type`, `ALTER TYPE my_type`)
  Type,
}

/// Config for dispatch handlers that parse `<object_tokens> [modifiers] target [post]`
#[derive(Debug, Clone, Copy)]
pub struct ObjectHandlerConfig {
  pub prefix: &'static [OreqlSyntaxKind],
  pub node_kind: OreqlSyntaxKind,
  pub target_kind: ObjectTargetKind,
}

impl ParserContext<'_> {
  /// Parse `IF EXISTS` wrapped in [`OreqlSyntaxKind::IfExistsClause`]
  #[inline]
  pub fn parse_if_exists_clause<D: DialectParser>(&mut self) {
    self.builder.start_node();
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordIf));
    self.eat_next_significant_token::<D>(); // IF
    self.expect::<D>(
      OreqlSyntaxKind::KeywordExists,
      OreqlDiagnosticKind::ExpectedToken { expected: "EXISTS" },
    );
    self.builder.finish_node(OreqlSyntaxKind::IfExistsClause);
  }

  /// Parse `IF NOT EXISTS` wrapped in [`OreqlSyntaxKind::IfNotExistsClause`]
  #[inline]
  pub fn parse_if_not_exists_clause<D: DialectParser>(&mut self) {
    self.builder.start_node();
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordIf));
    self.eat_next_significant_token::<D>(); // IF
    self.expect::<D>(
      OreqlSyntaxKind::KeywordNot,
      OreqlDiagnosticKind::ExpectedToken { expected: "NOT" },
    );
    self.expect::<D>(
      OreqlSyntaxKind::KeywordExists,
      OreqlDiagnosticKind::ExpectedToken { expected: "EXISTS" },
    );
    self.builder.finish_node(OreqlSyntaxKind::IfNotExistsClause);
  }
}
