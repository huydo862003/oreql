mod bulk;
mod exec;
mod for_clauses;
mod query_hints;
mod service_broker;

pub use bulk::*;
pub use exec::*;
pub use for_clauses::*;
pub use query_hints::*;
pub use service_broker::*;

use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::TsqlDialect;

/// Parse comma-separated expressions until statement end
#[inline]
pub(super) fn parse_tsql_expression_list(context: &mut ParserContext<'_>) {
  TsqlDialect::parse_expression(context);
  while context.eat_if::<TsqlDialect>(OreqlSyntaxKind::Comma) {
    TsqlDialect::parse_expression(context);
  }
}
