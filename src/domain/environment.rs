#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnvironmentVariable {
    pub id: u64,
    pub key: String,
    pub value: String,
    pub enabled: bool,
    pub secret: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnvironmentProfile {
    pub name: String,
    pub variables: Vec<EnvironmentVariable>,
}

impl Default for EnvironmentProfile {
    fn default() -> Self {
        Self {
            name: "Development".to_owned(),
            variables: vec![
                EnvironmentVariable {
                    id: 1,
                    key: "BASE_URL".to_owned(),
                    value: "http://localhost:8080".to_owned(),
                    enabled: true,
                    secret: false,
                },
                EnvironmentVariable {
                    id: 2,
                    key: "API_TOKEN".to_owned(),
                    value: String::new(),
                    enabled: true,
                    secret: true,
                },
            ],
        }
    }
}
