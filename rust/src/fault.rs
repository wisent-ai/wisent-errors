//! A failure carried up through `?` in a program that reports rather than
//! matches: what was said where it broke, and what each layer above was doing
//! when it reached that layer.
//!
//! `Fault` keeps every layer as the value it was given, so a caller that does
//! match one kind can still ask for it by its type ([`Fault::downcast_ref`],
//! [`Fault::is`], [`Fault::downcast`]), whether it is the error the fault
//! began as or a value a layer above said about it.
//!
//! Shown plainly (`{}`) it says the outermost thing being done; shown with
//! `{:#}` it says the whole way down, each layer joined by `: `.

use std::any::Any;
use std::error::Error;
use std::fmt;

/// Every error a program reports, with what it was doing when each layer met it.
pub struct Fault {
    origin: Part,
    /// What each layer was doing, innermost first.
    doing: Vec<Part>,
}

/// The outcome of work that reports a [`Fault`] when it does not finish.
pub type Fallible<T, E = Fault> = Result<T, E>;

/// One layer of a fault: a value said about it, or an error raised in it.
enum Part {
    Said(Said),
    Raised(Box<dyn Raised>),
}

impl Part {
    fn error(&self) -> &(dyn Error + Send + Sync + 'static) {
        match self {
            Part::Said(said) => said,
            Part::Raised(raised) => (**raised).as_error(),
        }
    }

    fn any(&self) -> &dyn Any {
        match self {
            Part::Said(said) => (*said.0).as_any(),
            Part::Raised(raised) => (**raised).as_any(),
        }
    }

    fn into_any(self) -> Box<dyn Any> {
        match self {
            Part::Said(said) => said.0.into_any(),
            Part::Raised(raised) => raised.into_any(),
        }
    }
}

/// A value said about a fault, kept as the value it is.
struct Said(Box<dyn Told>);

impl fmt::Display for Said {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&*self.0, f)
    }
}

impl fmt::Debug for Said {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&*self.0, f)
    }
}

impl Error for Said {}

/// What a value said about a fault is: shown, and asked for by its type.
trait Told: fmt::Display + Send + Sync + 'static {
    fn as_any(&self) -> &dyn Any;
    fn into_any(self: Box<Self>) -> Box<dyn Any>;
}

impl<T: fmt::Display + Send + Sync + 'static> Told for T {
    fn as_any(&self) -> &dyn Any {
        self
    }

    fn into_any(self: Box<Self>) -> Box<dyn Any> {
        self
    }
}

/// What an error raised in a fault is: a standard error, and asked for by its type.
trait Raised: Error + Send + Sync + 'static {
    fn as_error(&self) -> &(dyn Error + Send + Sync + 'static);
    fn as_any(&self) -> &dyn Any;
    fn into_any(self: Box<Self>) -> Box<dyn Any>;
}

impl<E: Error + Send + Sync + 'static> Raised for E {
    fn as_error(&self) -> &(dyn Error + Send + Sync + 'static) {
        self
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn into_any(self: Box<Self>) -> Box<dyn Any> {
        self
    }
}

impl<E: Error + Send + Sync + 'static> From<E> for Fault {
    fn from(origin: E) -> Fault {
        Fault::new(origin)
    }
}

impl fmt::Display for Fault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if f.alternate() {
            let layers: Vec<String> = self.layers().map(ToString::to_string).collect();
            return f.write_str(&layers.join(": "));
        }
        match self.doing.last() {
            Some(outermost) => fmt::Display::fmt(outermost.error(), f),
            None => fmt::Display::fmt(self.origin.error(), f),
        }
    }
}

/// The outermost layer, then `Caused by:` and every layer below it, one per
/// line: numbered when there are several, each line of a layer indented
/// under its first.
impl fmt::Debug for Fault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut layers = self.layers().map(ToString::to_string);
        if let Some(outermost) = layers.next() {
            f.write_str(&outermost)?;
        }
        let below: Vec<String> = layers.collect();
        if below.is_empty() {
            return Ok(());
        }
        f.write_str("\n\nCaused by:")?;
        let numbered = below.len() > 1;
        for (depth, layer) in below.iter().enumerate() {
            for (line, text) in layer.split('\n').enumerate() {
                match (line, numbered) {
                    (0, true) => write!(f, "\n{depth: >5}: ")?,
                    (_, true) => f.write_str("\n       ")?,
                    (_, false) => f.write_str("\n    ")?,
                }
                f.write_str(text)?;
            }
        }
        Ok(())
    }
}

impl std::ops::Deref for Fault {
    type Target = dyn Error + Send + Sync + 'static;

    fn deref(&self) -> &Self::Target {
        self.origin.error()
    }
}

/// A fault as a standard error, for an interface that takes one.
struct Carried(Fault);

impl fmt::Display for Carried {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:#}", self.0)
    }
}

impl fmt::Debug for Carried {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&self.0, f)
    }
}

impl Error for Carried {}

impl From<Fault> for Box<dyn Error + Send + Sync + 'static> {
    fn from(fault: Fault) -> Self {
        Box::new(Carried(fault))
    }
}

impl From<Fault> for Box<dyn Error + 'static> {
    fn from(fault: Fault) -> Self {
        Box::new(Carried(fault))
    }
}

/// Saying what was being done when work did not finish.
pub trait Within<T> {
    /// The outcome, its fault met while doing what `what` says; `what` is
    /// kept, so a caller can ask for it by its type.
    fn within(self, what: impl fmt::Display + Send + Sync + 'static) -> Fallible<T>;

    /// The outcome, its fault met while doing what `what` says; `what` is
    /// asked only when there is a fault.
    fn within_with<D: fmt::Display + Send + Sync + 'static>(self, what: impl FnOnce() -> D) -> Fallible<T>;
}

impl<T, E: Into<Fault>> Within<T> for Result<T, E> {
    fn within(self, what: impl fmt::Display + Send + Sync + 'static) -> Fallible<T> {
        self.map_err(|error| Into::<Fault>::into(error).within(what))
    }

    fn within_with<D: fmt::Display + Send + Sync + 'static>(self, what: impl FnOnce() -> D) -> Fallible<T> {
        self.map_err(|error| Into::<Fault>::into(error).within(what()))
    }
}

impl<T> Within<T> for Option<T> {
    fn within(self, what: impl fmt::Display + Send + Sync + 'static) -> Fallible<T> {
        self.ok_or_else(|| Fault::said(what))
    }

    fn within_with<D: fmt::Display + Send + Sync + 'static>(self, what: impl FnOnce() -> D) -> Fallible<T> {
        self.ok_or_else(|| Fault::said(what()))
    }
}

/// How [`fault!`] makes a fault of one value: an error or a fault becomes
/// the fault it is, anything else that is shown becomes a fault that began
/// as it. Chosen by method lookup, which tries the value before a reference
/// to it.
#[doc(hidden)]
pub mod made;

mod making;


/// A [`Fault`] that began as the sentence the arguments format, or as the
/// value given: an error stays the error it is.
#[macro_export]
macro_rules! fault {
    ($said:literal $(,)?) => {
        $crate::Fault::said(::std::format!($said))
    };
    ($format:literal, $($argument:tt)+) => {
        $crate::Fault::said(::std::format!($format, $($argument)+))
    };
    ($said:expr $(,)?) => {{
        #[allow(unused_imports)]
        use $crate::made::{RaisedKind as _, SaidKind as _};
        let said = $said;
        (&said).fault_kind().fault(said)
    }};
}

/// Return the [`Fault`] [`fault!`] makes of the arguments.
#[macro_export]
macro_rules! fail {
    ($($argument:tt)+) => {
        return ::std::result::Result::Err($crate::fault!($($argument)+).into())
    };
}

/// Return the [`Fault`] the arguments say unless `condition` holds; with no
/// sentence, the fault names the condition that did not hold.
#[macro_export]
macro_rules! require {
    ($condition:expr $(,)?) => {
        if !$condition {
            $crate::fail!(::std::concat!("Condition failed: `", ::std::stringify!($condition), "`"));
        }
    };
    ($condition:expr, $($argument:tt)+) => {
        if !$condition {
            $crate::fail!($($argument)+);
        }
    };
}
