//! A fault made and read: from an error or from what was said, placed within
//! what it was doing and above the layer that failed, and its origin and layers
//! read back.

use super::*;

impl Fault {
    /// A fault that began as `origin`.
    pub fn new<E: Error + Send + Sync + 'static>(origin: E) -> Fault {
        Fault { origin: Part::Raised(Box::new(origin)), doing: Vec::new() }
    }

    /// A fault that began as what `said` says, with no error below it; `said`
    /// is kept, so a caller can ask for it by its type.
    pub fn said(said: impl fmt::Display + Send + Sync + 'static) -> Fault {
        Fault { origin: Part::Said(Said(Box::new(said))), doing: Vec::new() }
    }

    /// This fault, met while doing what `what` says; the same word as
    /// [`Within::within`] says on an outcome. `what` is kept, so a caller can
    /// ask for it by its type.
    pub fn within(mut self, what: impl fmt::Display + Send + Sync + 'static) -> Fault {
        self.doing.push(Part::Said(Said(Box::new(what))));
        self
    }

    /// This fault with the error `layer` raised above it: one of its
    /// [`layers`](Fault::layers), as the error it is.
    pub fn above<E: Error + Send + Sync + 'static>(mut self, layer: E) -> Fault {
        self.doing.push(Part::Raised(Box::new(layer)));
        self
    }

    /// The outermost layer that is an `E`: one raised or said above the
    /// origin, or the origin itself.
    pub fn downcast_ref<E: 'static>(&self) -> Option<&E> {
        self.doing
            .iter()
            .rev()
            .chain(std::iter::once(&self.origin))
            .find_map(|part| part.any().downcast_ref::<E>())
    }

    /// Whether a layer of this fault is an `E`.
    pub fn is<E: 'static>(&self) -> bool {
        self.downcast_ref::<E>().is_some()
    }

    /// What this fault began as, when it is an `E`; the fault itself
    /// otherwise.
    pub fn downcast<E: 'static>(self) -> Result<E, Fault> {
        if !self.origin.any().is::<E>() {
            return Err(self);
        }
        match self.origin.into_any().downcast::<E>() {
            Ok(found) => Ok(*found),
            // discarded: the origin was just found to be E, so this arm cannot run and its value says nothing
            Err(_) => unreachable!("the origin was just found to be the type asked for"),
        }
    }

    /// The error this fault began as.
    pub fn origin(&self) -> &(dyn Error + Send + Sync + 'static) {
        self.origin.error()
    }

    /// Every layer from the outermost thing being done down to the last
    /// error below the origin.
    pub fn layers(&self) -> impl Iterator<Item = &(dyn Error + 'static)> + '_ {
        let doing = self.doing.iter().rev().map(|part| part.error() as &(dyn Error + 'static));
        let origin: &(dyn Error + 'static) = self.origin.error();
        doing.chain(std::iter::successors(Some(origin), |&error| error.source()))
    }
}
