mod copy;
mod pivot;
mod sample;
mod table_expression;
mod unpivot;

pub use copy::*;
pub use pivot::*;
pub use sample::*;
pub use table_expression::*;
pub use unpivot::*;

/// [Dispatch handler] Parse `WITH ORDINALITY` table expression postfix for DuckDB
/// (wired via `table_expression_postfixes`)
pub fn parse_duckdb_with_ordinality_postfix(context: &mut crate::base_dialect::ParserContext<'_>) {
  use crate::OreqlSyntaxKind;
  use crate::dialects::DuckdbDialect;
  context.eat_next_significant_token::<DuckdbDialect>(); // WITH
  context.eat_next_significant_token::<DuckdbDialect>(); // ORDINALITY
  context
    .builder
    .finish_node(OreqlSyntaxKind::TableOrdinalityExpression);
}
