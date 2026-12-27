#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Contract {
    pub optional: bool,
    pub components: &'static [&'static str],
}

pub const CONTRACT: Contract = Contract {
    optional: true,
    components: &[
        "button", "input", "select", "checkbox", "badge", "card", "table", "dialog", "menu",
        "toast", "loading", "empty", "error",
    ],
};

pub fn contract() -> Contract {
    CONTRACT
}
