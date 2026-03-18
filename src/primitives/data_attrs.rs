#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DataState {
    Open,
    Closed,
    Checked,
    Active,
    Disabled,
    Selected,
    FocusVisible,
}

impl DataState {
    pub fn attr_name(&self) -> &'static str {
        match self {
            Self::Open => "data-open",
            Self::Closed => "data-closed",
            Self::Checked => "data-checked",
            Self::Active => "data-active",
            Self::Disabled => "data-disabled",
            Self::Selected => "data-selected",
            Self::FocusVisible => "data-focus-visible",
        }
    }
}
