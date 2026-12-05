use async_trait::async_trait;
use std::collections::BTreeSet;
use std::sync::Arc;

use crate::domain::moderator::rules::KeyUse;

use crate::domain::moderator::ports::{
    Err, Group, GroupAdministration, GroupConfig, GroupId, GroupModerator, KeyCheck,
    MessengerGroup, MessengerGroupId, ModerationRepository, ModerationRule, OpenRouter,
    UserId,
};

#[cfg(test)]
mod tests;

pub struct GroupAdministrationApplication {
    repository: Arc<dyn ModerationRepository>,
    group_moderator: Arc<dyn GroupModerator>,
    /// Asks OpenRouter about every key a saved rule set carries and the model
    /// it is to ask, before the rules are stored.
    openrouter: Arc<dyn OpenRouter>,
}

impl GroupAdministrationApplication {
    pub fn new(
        repository: Arc<dyn ModerationRepository>,
        group_moderator: Arc<dyn GroupModerator>,
        openrouter: Arc<dyn OpenRouter>,
    ) -> Self {
        Self {
            repository,
            group_moderator,
            openrouter,
        }
    }

    async fn check_ownership(&self, user_id: UserId, group_id: GroupId) -> Result<(), Err> {
        match self.repository.get_owner_by_id(&group_id).await? {
            None => Err(format!("Group {} is not registered", group_id).into()),
            Some(owner_id) if owner_id != user_id => {
                Err(format!("User {} is not the owner of group {}", user_id, group_id).into())
            }
            Some(_) => Ok(()),
        }
    }

    /// Ask OpenRouter about every distinct key in `rules`, wherever in a
    /// tree it sits, for each model a key is to ask. The first check that
    /// does not pass stops the save.
    async fn verify_api_keys(&self, rules: &[ModerationRule]) -> Result<(), Err> {
        let checks: BTreeSet<KeyUse> = rules.iter().flat_map(|rule| rule.key_uses()).collect();
        for key_use in &checks {
            let check = match key_use {
                KeyUse::OpenRouterModel { api_key, model } => {
                    self.openrouter.verify_model(api_key, model).await
                }
            };
            if check != KeyCheck::Valid {
                return Err(key_check_error(key_use, check).into());
            }
        }
        Ok(())
    }
}

/// What to tell the owner about a key the provider did not accept. The key is
/// named by its last characters only: the message goes to the chat and the
/// logs.
fn key_check_error(key_use: &KeyUse, check: KeyCheck) -> String {
    let key = match key_use {
        KeyUse::OpenRouterModel { api_key, .. } => api_key,
    };
    let tail: String = {
        let mut tail: Vec<char> = key.chars().rev().take(4).collect();
        tail.reverse();
        tail.into_iter().collect()
    };
    let key = format!("…{tail}");
    match key_use {
        KeyUse::OpenRouterModel { model, .. } => openrouter_key_check_error(&key, model, check),
    }
}

fn openrouter_key_check_error(key: &str, model: &str, check: KeyCheck) -> String {
    match check {
        KeyCheck::Valid => format!("The OpenRouter API key {key} works with {model}"),
        KeyCheck::Rejected => format!(
            "OpenRouter rejected the API key {key}. Check that it was copied whole and has not been deleted or disabled at openrouter.ai/settings/keys."
        ),
        KeyCheck::Forbidden => format!(
            "The OpenRouter API key {key} may not use {model}. Check the key's guardrail at openrouter.ai/settings/keys."
        ),
        KeyCheck::QuotaExceeded => format!(
            "OpenRouter refused the API key {key}: the account has no credits left, or the key has spent its own credit limit. Add credits at openrouter.ai/settings/credits."
        ),
        KeyCheck::ModelUnavailable => format!(
            "The OpenRouter API key {key} cannot have {model} answer: no provider of that model currently takes a strict JSON answer without collecting data. Pick another model."
        ),
        KeyCheck::Unreachable => format!(
            "Could not reach OpenRouter to check the API key {key}. Send the link again in a minute."
        ),
    }
}

#[async_trait]
impl GroupAdministration for GroupAdministrationApplication {
    async fn try_join_group(&self, owner_id: UserId, group: &MessengerGroup) -> Result<Group, Err> {
        let messenger_group_id = group.id;
        let existing_owner = self
            .repository
            .get_owner_by_messenger_id(&messenger_group_id)
            .await?;
        if existing_owner.is_some() {
            return Err(format!("Group {} is already registered", messenger_group_id).into());
        }
        self.group_moderator.join_group(group.id).await?;
        let group_id = self
            .repository
            .save_owner(&messenger_group_id, &group.name, &owner_id)
            .await?;
        Ok(Group {
            id: group_id,
            owner_id,
            name: group.name.clone(),
        })
    }

    async fn remove_group(&self, messenger_group_id: MessengerGroupId) -> Result<(), Err> {
        self.repository.delete_group_data(&messenger_group_id).await
    }

    async fn get_groups_by_owner_id(&self, owner_id: &UserId) -> Result<Vec<Group>, Err> {
        self.repository.get_groups_by_owner_id(owner_id).await
    }

    async fn get_group_config(
        &self,
        user_id: UserId,
        group_id: GroupId,
    ) -> Result<GroupConfig, Err> {
        self.check_ownership(user_id, group_id).await?;
        self.repository.get_group_config(&group_id).await
    }

    async fn set_group_config(
        &self,
        user_id: UserId,
        group_id: GroupId,
        config: GroupConfig,
    ) -> Result<(), Err> {
        self.check_ownership(user_id, group_id).await?;

        let mut config = config;
        for rule in &mut config.rules {
            rule.normalize_and_validate()?;
        }
        self.verify_api_keys(&config.rules).await?;

        self.repository.set_group_config(&group_id, &config).await
    }
}
