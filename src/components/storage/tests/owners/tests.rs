//! The groups and their owners: a group registered to its owner, listed in
//! their `/groups`, renamed, refused when registered again, and forgotten
//! with its rules. [US-B1, US-B3, US-B4, US-B6]

use crate::db::*;
use storage::ports::{ContainsWords, ModerateMessage, ModerationAction, ModerationCondition};

fn rule() -> storage::ports::RuleDraft {
    message_rule(
        vec![ModerationAction::ModerateMessage(ModerateMessage {})],
        ModerationCondition::ContainsWords(ContainsWords {
            keywords: vec!["casino".to_string()],
        }),
    )
}

// US-B1, US-B4
#[tokio::test]
async fn a_registered_group_is_its_owners_by_either_id() {
    let repo = Repo(db().await);
    let group_id = repo.save_owner(&900, "Crypto Chat", &7).await.unwrap();

    assert_eq!(repo.get_owner_by_messenger_id(&900).await.unwrap(), Some(7));
    assert_eq!(repo.get_owner_by_id(&group_id).await.unwrap(), Some(7));
    let group = repo.get_group_by_messenger_id(&900).await.unwrap().unwrap();
    assert_eq!(
        (group.id, group.owner_id, group.name.as_str()),
        (group_id, 7, "Crypto Chat")
    );
    let groups = repo.get_groups_by_owner_id(&7).await.unwrap();
    assert_eq!(groups.len(), 1);
    assert_eq!(groups[0].id, group_id);
    assert!(repo.get_groups_by_owner_id(&8).await.unwrap().is_empty());
}

#[tokio::test]
async fn an_unknown_group_has_no_owner() {
    let repo = Repo(db().await);
    assert_eq!(repo.get_owner_by_messenger_id(&900).await.unwrap(), None);
    assert_eq!(repo.get_owner_by_id(&12345).await.unwrap(), None);
    assert!(
        repo.get_group_by_messenger_id(&900)
            .await
            .unwrap()
            .is_none()
    );
}

// US-B4
#[tokio::test]
async fn a_renamed_group_is_listed_under_its_new_name() {
    let repo = Repo(db().await);
    repo.save_owner(&900, "Crypto Chat", &7).await.unwrap();
    repo.set_group_name(&900, "Crypto Talk").await.unwrap();
    let groups = repo.get_groups_by_owner_id(&7).await.unwrap();
    assert_eq!(groups[0].name, "Crypto Talk");
}

// US-B3
#[tokio::test]
async fn a_group_registered_already_is_refused_and_stays_as_it_was() {
    let repo = Repo(db().await);
    let group_id = repo.save_owner(&900, "Crypto Chat", &7).await.unwrap();
    repo.set_group_rules(&group_id, &[rule()]).await.unwrap();

    assert!(repo.save_owner(&900, "Crypto Talk", &8).await.is_err());

    assert_eq!(repo.get_owner_by_id(&group_id).await.unwrap(), Some(7));
    assert_eq!(
        repo.get_groups_by_owner_id(&7).await.unwrap()[0].name,
        "Crypto Chat"
    );
    assert!(repo.get_groups_by_owner_id(&8).await.unwrap().is_empty());
    assert_eq!(repo.get_group_rules(&group_id).await.unwrap(), vec![rule()]);
}

// US-B6
#[tokio::test]
async fn a_forgotten_group_is_gone_with_its_rules() {
    let repo = Repo(db().await);
    let group_id = repo.save_owner(&900, "Crypto Chat", &7).await.unwrap();
    repo.set_group_rules(&group_id, &[rule()]).await.unwrap();

    repo.delete_group_data(&900).await.unwrap();

    assert!(repo.get_groups_by_owner_id(&7).await.unwrap().is_empty());
    assert_eq!(repo.get_owner_by_messenger_id(&900).await.unwrap(), None);
    assert!(
        repo.get_group_rules_by_messenger_id(&900)
            .await
            .unwrap()
            .is_empty()
    );
}
