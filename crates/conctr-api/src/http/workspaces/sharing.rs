use super::*;

pub(super) async fn list(
    State(state): State<Installation>,
    Extension(principal): Extension<Arc<SessionPrincipal>>,
    Path(id): Path<WorkspaceId>,
) -> Result<Json<ApiResponse<CredentialShares>>, Problem> {
    let access = authorize(&state, &principal, id, Permission::Read).await?;
    let repo = state.credentials.as_deref().ok_or_else(unavailable)?;
    let mut result = CredentialShares {
        incoming: Vec::new(),
        outgoing: Vec::new(),
    };
    for (allowed, incoming, target) in [
        (
            access.allows(Permission::UseCredentials),
            true,
            &mut result.incoming,
        ),
        (
            access.allows(Permission::ShareCredentials),
            false,
            &mut result.outgoing,
        ),
    ] {
        if allowed {
            *target = repo
                .shares(id, incoming)
                .await
                .map_err(|_| unavailable())?
                .into_iter()
                .map(
                    |(credential, source, source_name, recipient, recipient_name)| {
                        CredentialShare {
                            credential,
                            source,
                            source_name,
                            recipient,
                            recipient_name,
                        }
                    },
                )
                .collect();
        }
    }

    Ok(Json(ApiResponse::new(result)))
}

pub(super) async fn change(
    State(state): State<Installation>,
    Extension(principal): Extension<Arc<SessionPrincipal>>,
    Path(id): Path<WorkspaceId>,
    Json(input): Json<CredentialShareChange>,
) -> Result<StatusCode, Problem> {
    let _access = authorize(&state, &principal, id, Permission::ShareCredentials).await?;
    let repo = state.credentials.as_deref().ok_or_else(unavailable)?;
    if input.enabled {
        if id == input.recipient {
            return Err(Problem::new(
                Kind::Validation,
                "Select a different workspace.",
            ));
        }
        if !repo
            .grant_use(
                id,
                input.credential_id,
                input.recipient,
                &principal.account_id,
            )
            .await
            .map_err(credentials::write_problem)?
        {
            return Err(Problem::new(
                Kind::Missing,
                "Credential or recipient workspace not found.",
            ));
        }
    } else {
        repo.revoke_use(id, input.credential_id, input.recipient)
            .await
            .map_err(|_| unavailable())?;
    }

    tracing::info!(principal_id = principal.account_id, workspace_id = %id, recipient_id = %input.recipient,
        credential_id = %input.credential_id, enabled = input.enabled, "workspace.credential_share.changed");

    Ok(StatusCode::NO_CONTENT)
}
