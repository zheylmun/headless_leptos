use leptos::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpenClosedState {
    Open,
    Closed,
}

impl OpenClosedState {
    pub fn is_open(self) -> bool {
        self == Self::Open
    }

    pub fn is_closed(self) -> bool {
        self == Self::Closed
    }

    #[must_use]
    pub fn toggle(self) -> Self {
        match self {
            Self::Open => Self::Closed,
            Self::Closed => Self::Open,
        }
    }
}

impl From<bool> for OpenClosedState {
    fn from(open: bool) -> Self {
        if open { Self::Open } else { Self::Closed }
    }
}

impl From<OpenClosedState> for bool {
    fn from(state: OpenClosedState) -> Self {
        state.is_open()
    }
}

#[derive(Clone, Copy)]
pub struct OpenClosedContext {
    pub state: Signal<OpenClosedState>,
}

pub fn provide_open_closed(state: Signal<OpenClosedState>) {
    provide_context(OpenClosedContext { state });
}

pub fn use_open_closed() -> Option<OpenClosedContext> {
    use_context::<OpenClosedContext>()
}
