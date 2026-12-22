use crate::OreqlSyntaxKind::String;
use crate::base_dialect::ParserContext;
use crate::dialects::RedshiftDialect;

/// [Backbone handler] Consume the string following NAMESPACE in GRANT ... TO NAMESPACE 'ns_id'
pub fn parse_redshift_grant_grantee_suffix(context: &mut ParserContext<'_>) {
  if context.is_at_significant_kind::<RedshiftDialect>(String) {
    context.eat_next_significant_token::<RedshiftDialect>();
  }
}
