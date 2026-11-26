#[derive(Debug)]
pub struct PriteError {
    pub message: String,
    pub solution: String,
}

impl PriteError {
    pub fn new(message: impl Into<String>, solution: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            solution: solution.into(),
        }
    }
}

impl std::fmt::Display for PriteError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Error: {}. Solution: {}.", self.message, self.solution)
    }
}
