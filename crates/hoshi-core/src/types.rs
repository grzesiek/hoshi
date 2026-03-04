use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum StepKind {
    Given,
    When,
    Then,
}

impl fmt::Display for StepKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            StepKind::Given => write!(f, "Given"),
            StepKind::When => write!(f, "When"),
            StepKind::Then => write!(f, "Then"),
        }
    }
}

#[derive(Debug, Clone)]
pub struct Step {
    pub kind: StepKind,
    pub text: String,
    pub params: HashMap<String, String>,
    pub run_name: String,
    pub body: Option<String>,
}

#[derive(Debug, Clone)]
pub struct Scenario {
    pub name: String,
    pub steps: Vec<Step>,
}

#[derive(Debug, Clone)]
pub enum StepResult {
    Passed { duration_ms: u64 },
    Failed { duration_ms: u64, stderr: String },
}

impl StepResult {
    pub fn is_passed(&self) -> bool {
        matches!(self, StepResult::Passed { .. })
    }
}

#[derive(Debug, Clone)]
pub struct ScenarioResult {
    pub scenario: Scenario,
    pub step_results: Vec<(Step, StepResult)>,
}

impl ScenarioResult {
    pub fn is_passed(&self) -> bool {
        self.step_results.iter().all(|(_, r)| r.is_passed())
    }
}

#[derive(Debug, Clone)]
pub struct VerifyResult {
    pub file: String,
    pub scenario_results: Vec<ScenarioResult>,
}

impl VerifyResult {
    pub fn passed_scenarios(&self) -> usize {
        self.scenario_results.iter().filter(|s| s.is_passed()).count()
    }

    pub fn failed_scenarios(&self) -> usize {
        self.scenario_results.iter().filter(|s| !s.is_passed()).count()
    }

    pub fn total_steps(&self) -> usize {
        self.scenario_results.iter().map(|s| s.step_results.len()).sum()
    }

    pub fn is_passed(&self) -> bool {
        self.scenario_results.iter().all(|s| s.is_passed())
    }
}

/// Parsed markdown file with prompt and spec sections
#[derive(Debug, Clone)]
pub struct MarkdownFile {
    pub prompt: String,
    pub spec: Option<String>,
    pub scenarios: Vec<Scenario>,
}
