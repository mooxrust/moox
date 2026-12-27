#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Admin,
    Web,
    Both,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Component {
    pub name: &'static str,
    pub side: Side,
    pub variants: &'static [&'static str],
    pub admin_markers: &'static [&'static str],
    pub web_markers: &'static [&'static str],
}

pub const COMPONENTS: &[Component] = &[
    Component {
        name: "button",
        side: Side::Both,
        variants: &[
            "default",
            "outline",
            "secondary",
            "ghost",
            "destructive",
            "link",
        ],
        admin_markers: &["components/ui/button.tsx", "function Button("],
        web_markers: &["class=\"btn\"", "class='btn'"],
    },
    Component {
        name: "input",
        side: Side::Both,
        variants: &["default"],
        admin_markers: &["components/ui/input.tsx", "function Input("],
        web_markers: &["class=\"input\"", "class='input'"],
    },
    Component {
        name: "select",
        side: Side::Admin,
        variants: &["default"],
        admin_markers: &["components/ui/select.tsx", "function Select("],
        web_markers: &[],
    },
    Component {
        name: "checkbox",
        side: Side::Admin,
        variants: &["default"],
        admin_markers: &["components/ui/checkbox.tsx", "function Checkbox("],
        web_markers: &[],
    },
    Component {
        name: "badge",
        side: Side::Admin,
        variants: &["default", "secondary", "outline", "destructive"],
        admin_markers: &["components/ui/badge.tsx", "function Badge("],
        web_markers: &[],
    },
    Component {
        name: "card",
        side: Side::Both,
        variants: &["default", "sm"],
        admin_markers: &["components/ui/card.tsx", "function Card("],
        web_markers: &["class=\"card\"", "class='card'"],
    },
    Component {
        name: "table",
        side: Side::Admin,
        variants: &["default"],
        admin_markers: &["components/ui/table.tsx", "function Table("],
        web_markers: &[],
    },
    Component {
        name: "dialog",
        side: Side::Admin,
        variants: &["default"],
        admin_markers: &["components/ui/dialog.tsx", "function Dialog("],
        web_markers: &[],
    },
    Component {
        name: "menu",
        side: Side::Admin,
        variants: &["default"],
        admin_markers: &["components/ui/menu.tsx", "function Menu("],
        web_markers: &[],
    },
    Component {
        name: "toast",
        side: Side::Admin,
        variants: &["default", "success", "warning", "destructive"],
        admin_markers: &["components/ui/toast.tsx", "function Toast("],
        web_markers: &[],
    },
    Component {
        name: "loading",
        side: Side::Admin,
        variants: &["default"],
        admin_markers: &["components/ui/loading.tsx", "function Loading("],
        web_markers: &[],
    },
    Component {
        name: "empty",
        side: Side::Admin,
        variants: &["default"],
        admin_markers: &["components/ui/empty.tsx", "function Empty("],
        web_markers: &[],
    },
    Component {
        name: "error",
        side: Side::Admin,
        variants: &["default"],
        admin_markers: &["components/ui/error.tsx", "function ErrorState("],
        web_markers: &[],
    },
];

pub fn component(name: &str) -> Option<&'static Component> {
    COMPONENTS.iter().find(|component| component.name == name)
}
