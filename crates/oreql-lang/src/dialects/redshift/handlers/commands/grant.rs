use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::RedshiftDialect;

/* Dispatch handlers */

/// [Dispatch handler] Parse `GRANT ROLE role_name TO [ROLE] grantee`
/// (wired via statement dispatch)
pub fn parse_redshift_grant_role(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  debug_assert!(context.is_at_significant_kind::<RedshiftDialect>(OreqlSyntaxKind::KeywordGrant));
  context.eat_next_significant_token::<RedshiftDialect>(); // GRANT
  context.eat_next_significant_token::<RedshiftDialect>(); // ROLE
  context.builder.start_node();
  context.builder.start_node();
  RedshiftDialect::parse_identifier(context); // role_name
  context.builder.finish_node(OreqlSyntaxKind::Privilege);
  context.builder.finish_node(OreqlSyntaxKind::PrivilegeList);
  context.eat_next_significant_token::<RedshiftDialect>(); // TO
  context.builder.start_node();
  context.builder.start_node();
  context.eat_if::<RedshiftDialect>(OreqlSyntaxKind::KeywordRole); // optional ROLE
  RedshiftDialect::parse_identifier(context); // grantee
  context.builder.finish_node(OreqlSyntaxKind::Grantee);
  context.builder.finish_node(OreqlSyntaxKind::GranteeList);
  context.builder.finish_node(OreqlSyntaxKind::GrantStatement);
}

/// [Dispatch handler] Parse `REVOKE ROLE role_name FROM [ROLE] grantee`
/// (wired via statement dispatch)
pub fn parse_redshift_revoke_role(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  debug_assert!(context.is_at_significant_kind::<RedshiftDialect>(OreqlSyntaxKind::KeywordRevoke));
  context.eat_next_significant_token::<RedshiftDialect>(); // REVOKE
  context.eat_next_significant_token::<RedshiftDialect>(); // ROLE
  context.builder.start_node();
  context.builder.start_node();
  RedshiftDialect::parse_identifier(context); // role_name
  context.builder.finish_node(OreqlSyntaxKind::Privilege);
  context.builder.finish_node(OreqlSyntaxKind::PrivilegeList);
  context.eat_next_significant_token::<RedshiftDialect>(); // FROM
  context.builder.start_node();
  context.builder.start_node();
  context.eat_if::<RedshiftDialect>(OreqlSyntaxKind::KeywordRole); // optional ROLE
  RedshiftDialect::parse_identifier(context); // grantee
  context.builder.finish_node(OreqlSyntaxKind::Grantee);
  context.builder.finish_node(OreqlSyntaxKind::GranteeList);
  context
    .builder
    .finish_node(OreqlSyntaxKind::RevokeStatement);
}
