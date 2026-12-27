pub const FORMAT_VERSION: u32 = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ApiKind {
    Admin,
    Website,
    Block,
}

impl ApiKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Admin => "admin",
            Self::Website => "website",
            Self::Block => "block",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Permission(&'static str);

impl Permission {
    pub const fn new(name: &'static str) -> Self {
        Self(name)
    }

    pub const fn as_str(self) -> &'static str {
        self.0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FieldKind {
    Integer,
    String,
    Timestamp,
}

impl FieldKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Integer => "integer",
            Self::String => "string",
            Self::Timestamp => "timestamp",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Field {
    pub name: &'static str,
    pub kind: FieldKind,
    pub hidden: bool,
    pub locked: bool,
    pub nullable: bool,
}

impl Field {
    pub const fn visible(name: &'static str, kind: FieldKind) -> Self {
        Self {
            name,
            kind,
            hidden: false,
            locked: false,
            nullable: false,
        }
    }

    pub const fn locked(name: &'static str, kind: FieldKind) -> Self {
        Self {
            name,
            kind,
            hidden: false,
            locked: true,
            nullable: false,
        }
    }

    pub const fn hidden(name: &'static str, kind: FieldKind) -> Self {
        Self {
            name,
            kind,
            hidden: true,
            locked: true,
            nullable: false,
        }
    }

    pub const fn nullable(mut self) -> Self {
        self.nullable = true;
        self
    }
}

#[derive(Clone, Debug)]
pub struct Column {
    pub field: &'static str,
    pub label: &'static str,
}

#[derive(Clone, Debug)]
pub struct Filter {
    pub name: &'static str,
    pub field: &'static str,
}

#[derive(Clone, Debug)]
pub struct Search {
    pub fields: Vec<&'static str>,
}

#[derive(Clone, Debug)]
pub struct Include {
    pub name: &'static str,
}

#[derive(Clone, Debug)]
pub struct EmptyState {
    pub title: &'static str,
    pub description: &'static str,
}

#[derive(Clone, Debug)]
pub struct ListUi {
    pub title: &'static str,
    pub description: &'static str,
    pub actions: Vec<&'static str>,
    pub search: bool,
    pub filters: Vec<&'static str>,
    pub views: Vec<&'static str>,
    pub columns: Vec<Column>,
    pub row_actions: Vec<&'static str>,
    pub pagination: bool,
    pub empty: EmptyState,
}

pub type ListHandler = std::sync::Arc<
    dyn Fn(
            laravel::http::Request,
        ) -> std::pin::Pin<
            Box<dyn std::future::Future<Output = laravel::Result<serde_json::Value>> + Send>,
        > + Send
        + Sync,
>;

pub type ShowHandler = std::sync::Arc<
    dyn Fn(
            laravel::http::Request,
            u64,
        ) -> std::pin::Pin<
            Box<dyn std::future::Future<Output = laravel::Result<serde_json::Value>> + Send>,
        > + Send
        + Sync,
>;

#[derive(Clone)]
pub struct Resource {
    pub name: &'static str,
    pub api: ApiKind,
    pub permission: Permission,
    pub fields: Vec<Field>,
    pub sorts: Vec<&'static str>,
    pub filters: Vec<Filter>,
    pub search: Search,
    pub includes: Vec<Include>,
    pub default_order: &'static str,
    pub default_page_size: u64,
    pub max_page_size: u64,
    pub preview: bool,
    pub list_ui: ListUi,
    pub list: ListHandler,
    pub show: ShowHandler,
}

impl Resource {
    pub fn new(name: &'static str, api: ApiKind, permission: Permission) -> Self {
        Self {
            name,
            api,
            permission,
            fields: Vec::new(),
            sorts: Vec::new(),
            filters: Vec::new(),
            search: Search { fields: Vec::new() },
            includes: Vec::new(),
            default_order: "id",
            default_page_size: 15,
            max_page_size: 50,
            preview: false,
            list_ui: ListUi {
                title: name,
                description: "",
                actions: Vec::new(),
                search: false,
                filters: Vec::new(),
                views: Vec::new(),
                columns: Vec::new(),
                row_actions: Vec::new(),
                pagination: true,
                empty: EmptyState {
                    title: "No records",
                    description: "",
                },
            },
            list: std::sync::Arc::new(|_| {
                Box::pin(async {
                    Ok(serde_json::json!({
                        "data": [],
                        "meta": {
                            "current_page": 1,
                            "last_page": 1,
                            "per_page": 15,
                            "total": 0
                        }
                    }))
                })
            }),
            show: std::sync::Arc::new(|_, _| Box::pin(async { Err(laravel::abort(404)) })),
        }
    }

    pub fn field(mut self, field: Field) -> Self {
        self.fields.push(field);
        self
    }

    pub fn sort(mut self, name: &'static str) -> Self {
        self.sorts.push(name);
        self
    }

    pub fn filter(mut self, name: &'static str, field: &'static str) -> Self {
        self.filters.push(Filter { name, field });
        self
    }

    pub fn search(mut self, fields: &[&'static str]) -> Self {
        self.search.fields = fields.to_vec();
        self.list_ui.search = true;
        self
    }

    pub fn include(mut self, name: &'static str) -> Self {
        self.includes.push(Include { name });
        self
    }

    pub fn default_order(mut self, order: &'static str) -> Self {
        self.default_order = order;
        self
    }

    pub fn page_size(mut self, default: u64, max: u64) -> Self {
        self.default_page_size = default;
        self.max_page_size = max;
        self
    }

    pub fn list_ui(mut self, ui: ListUi) -> Self {
        self.list_ui = ui;
        self
    }

    pub fn handlers(mut self, list: ListHandler, show: ShowHandler) -> Self {
        self.list = list;
        self.show = show;
        self
    }

    pub fn preview(mut self) -> Self {
        self.preview = true;
        self
    }

    pub fn visible_fields(&self) -> impl Iterator<Item = &Field> {
        self.fields.iter().filter(|field| !field.hidden)
    }

    pub fn field_named(&self, name: &str) -> Option<&Field> {
        self.fields.iter().find(|field| field.name == name)
    }

    pub fn allows_filter(&self, name: &str) -> bool {
        if name == "search" {
            return !self.search.fields.is_empty()
                && self
                    .search
                    .fields
                    .iter()
                    .all(|field| self.field_named(field).is_some_and(|item| !item.hidden));
        }
        self.filters.iter().any(|filter| {
            filter.name == name
                && self
                    .field_named(filter.field)
                    .is_some_and(|field| !field.hidden)
        })
    }

    pub fn allows_sort(&self, name: &str) -> bool {
        let field = name.strip_prefix('-').unwrap_or(name);
        self.sorts.contains(&field) && self.field_named(field).is_some_and(|item| !item.hidden)
    }

    pub fn allows_include(&self, name: &str) -> bool {
        self.includes.iter().any(|include| include.name == name)
    }

    pub fn validate(&self) -> laravel::Result<()> {
        if self.default_page_size == 0 || self.max_page_size < self.default_page_size {
            return Err(laravel::Error::msg(format!(
                "resource {} has an invalid page size",
                self.name
            )));
        }
        if !self.allows_sort(self.default_order) {
            return Err(laravel::Error::msg(format!(
                "resource {} has an invalid default order",
                self.name
            )));
        }
        for sort in &self.sorts {
            if !self.allows_sort(sort) {
                return Err(laravel::Error::msg(format!(
                    "resource {} cannot sort by {sort}",
                    self.name
                )));
            }
        }
        for filter in &self.filters {
            if !self.allows_filter(filter.name) {
                return Err(laravel::Error::msg(format!(
                    "resource {} cannot filter by {}",
                    self.name, filter.name
                )));
            }
        }
        if !self.search.fields.is_empty() && !self.allows_filter("search") {
            return Err(laravel::Error::msg(format!(
                "resource {} cannot search hidden fields",
                self.name
            )));
        }
        for column in &self.list_ui.columns {
            if !self
                .field_named(column.field)
                .is_some_and(|field| !field.hidden)
            {
                return Err(laravel::Error::msg(format!(
                    "resource {} cannot show column {}",
                    self.name, column.field
                )));
            }
        }
        for filter in &self.list_ui.filters {
            if !self.allows_filter(filter) {
                return Err(laravel::Error::msg(format!(
                    "resource {} cannot offer filter {filter}",
                    self.name
                )));
            }
        }
        Ok(())
    }
}

pub type EndpointHandler = std::sync::Arc<
    dyn Fn(
            laravel::http::Request,
        ) -> std::pin::Pin<
            Box<dyn std::future::Future<Output = laravel::Result<laravel::http::Response>> + Send>,
        > + Send
        + Sync,
>;

#[derive(Clone)]
pub struct Endpoint {
    pub name: &'static str,
    pub path: &'static str,
    pub api: ApiKind,
    pub permission: Permission,
    pub preview: bool,
    pub handler: EndpointHandler,
}

#[derive(Clone)]
pub struct Definition {
    pub format_version: u32,
    pub area: &'static str,
    pub resources: Vec<Resource>,
    pub endpoints: Vec<Endpoint>,
}

impl Definition {
    pub fn new(area: &'static str) -> Self {
        Self {
            format_version: FORMAT_VERSION,
            area,
            resources: Vec::new(),
            endpoints: Vec::new(),
        }
    }

    pub fn resource(mut self, resource: Resource) -> Self {
        self.resources.push(resource);
        self
    }

    pub fn endpoint(mut self, endpoint: Endpoint) -> Self {
        self.endpoints.push(endpoint);
        self
    }

    pub fn validate(&self) -> laravel::Result<()> {
        if self.format_version != FORMAT_VERSION {
            return Err(laravel::Error::msg(format!(
                "definition {} uses format version {}, expected {}",
                self.area, self.format_version, FORMAT_VERSION
            )));
        }
        for resource in &self.resources {
            resource.validate()?;
            for include in &resource.includes {
                if !self.resources.iter().any(|item| item.name == include.name) {
                    return Err(laravel::Error::msg(format!(
                        "resource {} includes unknown resource {}",
                        resource.name, include.name
                    )));
                }
            }
        }
        Ok(())
    }
}
