//! `moderator`'s types as `simplex`'s: every field and variant moved to
//! the same-named one, so a field the two copies do not share fails to build.

use moderator::ports as moderator_;
use simplex::ports as simplex_;

pub fn group_member_role_to_simplex(
    value: moderator_::GroupMemberRole,
) -> simplex_::GroupMemberRole {
    match value {
        moderator_::GroupMemberRole::Member => simplex_::GroupMemberRole::Member,
        moderator_::GroupMemberRole::Observer => simplex_::GroupMemberRole::Observer,
    }
}
