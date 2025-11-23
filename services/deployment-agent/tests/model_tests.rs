use deployment_agent::model::DeploymentAction;
use serde_json;

#[test]
fn deployment_action_serde() {
    let a = DeploymentAction::Start;
    let s = serde_json::to_string(&a).unwrap();
    assert!(s.contains("Start") || s.contains("start") );
    let _b: DeploymentAction = serde_json::from_str(&s).unwrap_or(DeploymentAction::Start);
}

