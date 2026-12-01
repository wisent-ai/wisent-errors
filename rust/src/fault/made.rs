use super::Fault;
use std::fmt;

pub struct Raised;
pub struct Said;

pub trait RaisedKind {
    fn fault_kind(&self) -> Raised {
        Raised
    }
}

impl<E: Into<Fault>> RaisedKind for E {}

pub trait SaidKind {
    fn fault_kind(&self) -> Said {
        Said
    }
}

impl<D: fmt::Display + Send + Sync + 'static> SaidKind for &D {}

impl Raised {
    pub fn fault(self, raised: impl Into<Fault>) -> Fault {
        raised.into()
    }
}

impl Said {
    pub fn fault(self, said: impl fmt::Display + Send + Sync + 'static) -> Fault {
        Fault::said(said)
    }
}
