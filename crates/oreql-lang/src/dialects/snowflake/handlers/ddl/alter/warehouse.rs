use crate::OreqlSyntaxKind::*;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::SnowflakeDialect;

/// [Dispatch handler] Parse `ALTER WAREHOUSE name action`
///
/// Handles warehouse-level actions:
/// - `SUSPEND`
/// - `RESUME`
/// - `RENAME TO new_name`
/// - `SET key = value [...]`
/// (wired via `alter_objects`)
pub fn parse_snowflake_alter_warehouse(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<SnowflakeDialect>(KeywordWarehouse));
  context.eat_next_significant_token::<SnowflakeDialect>(); // WAREHOUSE

  SnowflakeDialect::parse_name_reference(context);

  // Warehouse-level actions: SUSPEND, RESUME, RENAME TO, SET key = value
  match context.next_significant_kind::<SnowflakeDialect>() {
    KeywordSuspend | KeywordResume => {
      context.eat_next_significant_token::<SnowflakeDialect>();
    }
    KeywordRename => {
      context.eat_next_significant_token::<SnowflakeDialect>(); // RENAME
      context.eat_if::<SnowflakeDialect>(KeywordTo);
      SnowflakeDialect::parse_name_reference(context);
    }
    KeywordSet => {
      context.eat_next_significant_token::<SnowflakeDialect>(); // SET
      while !matches!(
        context.next_significant_kind::<SnowflakeDialect>(),
        Eof | Semicolon
      ) {
        context.eat_next_significant_token::<SnowflakeDialect>();
      }
    }
    _ => {}
  }

  context.builder.finish_node(AlterWarehouseStatement);
}
