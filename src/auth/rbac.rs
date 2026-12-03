#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Role {
    Viewer = 1,
    Operator = 2,
    Admin = 3,
}

impl Role {
    pub fn from_str(s: &str) -> Self {
        match s {
            "admin" => Role::Admin,
            "operator" => Role::Operator,
            _ => Role::Viewer,
        }
    }
}

pub fn has_permission(role: Role, action: &str) -> bool {
    match role {
        Role::Admin => true,
        Role::Operator => action != "admin",
        Role::Viewer => action == "view" || action == "read",
    }
}
