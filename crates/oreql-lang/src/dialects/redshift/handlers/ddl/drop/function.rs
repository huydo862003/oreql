use crate::OreqlSyntaxKind::*;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::RedshiftDialect;

use crate::dialects::redshift::handlers::ddl::drop::eat_param_list;

/// [Dispatch handler] Parse `DROP FUNCTION [IF EXISTS] name [(params)] [CASCADE|RESTRICT]`
/// (cursor at FUNCTION, outer DROP node started by `parse_drop`)
pub fn parse_redshift_drop_function(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<RedshiftDialect>(KeywordFunction));
  context.eat_next_significant_token::<RedshiftDialect>(); // FUNCTION
  RedshiftDialect::parse_drop_postfix_modifier(context);
  RedshiftDialect::parse_name_reference(context);
  eat_param_list(context);
  RedshiftDialect::parse_drop_post_name(context);
  context.builder.finish_node(DropFunctionWithParamsStatement);
}
