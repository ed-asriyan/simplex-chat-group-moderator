//! `bot_dm`'s types as `moderator`'s: every field and variant moved to
//! the same-named one, so a field the two copies do not share fails to build.

use bot_dm::ports as bot_dm_;
use moderator::ports as moderator_;

pub fn messenger_group_to_moderator(
    bot_dm_::MessengerGroup { id, name }: bot_dm_::MessengerGroup,
) -> moderator_::MessengerGroup {
    moderator_::MessengerGroup { id, name }
}
