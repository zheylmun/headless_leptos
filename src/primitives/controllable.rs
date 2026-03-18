use leptos::prelude::*;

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
        match controlled {
            Some(sig) => Self {
                read: sig,
                write: None,
                on_change,
            },
            None => {
                let (read, write) = signal(default_value);
                Self {
                    read: read.into(),
                    write: Some(write),
                    on_change,
                }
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
