//! A provider made after the glue that reaches it: `moderator` tells owners
//! through `bot_dm`, and `bot_dm` is made from `moderator`. The glue holds it by
//! a weak reference, so the two do not keep each other alive.

use std::sync::{Arc, OnceLock, Weak};

pub struct Late<T: ?Sized>(OnceLock<Weak<T>>);

impl<T: ?Sized> Default for Late<T> {
    fn default() -> Self {
        Late(OnceLock::new())
    }
}

impl<T: ?Sized> Late<T> {
    /// Once, as soon as the provider is made.
    pub fn set(&self, provider: &Arc<T>) {
        assert!(
            self.0.set(Arc::downgrade(provider)).is_ok(),
            "a late provider is set twice"
        );
    }

    /// The provider; it is reached only once it is made, while the
    /// composition root holds it.
    pub fn get(&self) -> Arc<T> {
        self.0
            .get()
            .and_then(Weak::upgrade)
            .expect("a late provider is reached before it is made")
    }
}
