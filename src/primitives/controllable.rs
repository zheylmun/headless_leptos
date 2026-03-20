use leptos::prelude::*;

/// State wrapper supporting both controlled and uncontrolled modes.
///
/// **Uncontrolled** (no external signal): owns an internal `ReadSignal`/`WriteSignal`
/// pair. [`set`](Self::set) writes to the internal signal *and* fires `on_change`.
///
/// **Controlled** (external `Signal<T>` provided): the parent owns the signal.
/// [`set`](Self::set) fires `on_change` but does **not** write internally — the
/// parent is responsible for updating its signal in the callback. If the parent
/// ignores the callback, the UI stays in sync with the parent's signal. This is
/// the standard controlled-component contract.
pub struct Controllable<T: Send + Sync + 'static> {
    read: Signal<T>,
    write: Option<WriteSignal<T>>,
    on_change: Option<Callback<T>>,
}

// Manual Clone/Copy impls to avoid requiring T: Copy.
// All fields (Signal, WriteSignal, Callback) are Copy regardless of T.
impl<T: Send + Sync + 'static> Clone for Controllable<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T: Send + Sync + 'static> Copy for Controllable<T> {}

impl<T: Clone + PartialEq + Send + Sync + 'static> Controllable<T> {
    pub fn new(
        controlled: Option<Signal<T>>,
        default_value: T,
        on_change: Option<Callback<T>>,
    ) -> Self {
        if let Some(sig) = controlled {
            Self {
                read: sig,
                write: None,
                on_change,
            }
        } else {
            let (read, write) = signal(default_value);
            Self {
                read: read.into(),
                write: Some(write),
                on_change,
            }
        }
    }

    pub fn get(&self) -> T {
        self.read.get()
    }

    pub fn with<R>(&self, f: impl Fn(&T) -> R) -> R {
        self.read.with(f)
    }

    pub fn set(&self, value: T) {
        if let Some(write) = self.write {
            write.set(value.clone());
        }
        if let Some(on_change) = self.on_change {
            on_change.run(value);
        }
    }

    pub fn read_signal(&self) -> Signal<T> {
        self.read
    }
}
