use std::collections::BTreeSet;
use std::process::Command;

use cedar_policy::{
    Authorizer, Context, Decision, Entities, Entity, EntityUid, PolicySet, Request,
};
use dekopon_openrouter_admin_provider::{OpenRouter, table::OPERATIONS};
use dekopon_provider_sdk::provider;
use serde_json::json;

const README: &str = include_str!("../README.md");
const SKILL: &str = include_str!("../skills/openrouter-admin/SKILL.md");

#[test]
fn readme_grants_only_the_named_reads_on_one_agent() {
    let example = README
        .split_once("```cedar\n")
        .unwrap()
        .1
        .split_once("\n```")
        .unwrap()
        .0;
    let filter = README
        .split_once("jq -sr '")
        .unwrap()
        .1
        .split_once("' api/operations.jsonl")
        .unwrap()
        .0;
    let output = Command::new("jq")
        .args(["-sr", filter, "api/operations.jsonl"])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let all = example.replace(
        r#"[Dekopon::Action::"openrouter-admin.credits.get"]"#,
        String::from_utf8(output.stdout).unwrap().trim(),
    );
    let member: EntityUid = r#"Dekopon::Principal::"member""#.parse().unwrap();
    let outsider = r#"Dekopon::Principal::"outsider""#.parse().unwrap();
    let group = r#"Dekopon::Group::"readers""#.parse().unwrap();
    let entities =
        Entities::from_entities([Entity::new_no_attrs(member.clone(), [group].into())], None)
            .unwrap();
    let authorizer = Authorizer::new();
    let reads: BTreeSet<_> = OPERATIONS
        .iter()
        .filter(|op| !op.writes())
        .map(|op| format!("openrouter-admin.{}", op.command.replace(' ', ".")))
        .collect();
    let manifest = provider::manifest::<OpenRouter>().unwrap();
    let gateway = "dekopon-gatewayd";
    for (source, expanded) in [(example, false), (all.as_str(), true)] {
        let policies: PolicySet = source.parse().unwrap();
        for capability in &manifest.capabilities {
            let id = capability.id.to_string();
            let allowed = reads.contains(&id) && (expanded || id == "openrouter-admin.credits.get");
            for (who, agent, via, provider, in_scope) in [
                (&member, "assistant", gateway, "openrouter-admin", true),
                (&outsider, "assistant", gateway, "openrouter-admin", false),
                (&member, "other", gateway, "openrouter-admin", false),
                (&member, "assistant", "other", "openrouter-admin", false),
                (&member, "assistant", gateway, "other", false),
            ] {
                let request = Request::new(
                    who.clone(),
                    format!(r#"Dekopon::Action::"{id}""#).parse().unwrap(),
                    format!(r#"Dekopon::Provider::"{provider}""#)
                        .parse()
                        .unwrap(),
                    Context::from_json_value(json!({"agent":agent,"via":via}), None).unwrap(),
                    None,
                )
                .unwrap();
                let response = authorizer.is_authorized(&request, &policies, &entities);
                assert_eq!(response.diagnostics().errors().count(), 0);
                assert_eq!(
                    response.decision(),
                    if in_scope && allowed {
                        Decision::Allow
                    } else {
                        Decision::Deny
                    },
                    "{id}"
                );
            }
        }
    }
}

#[test]
fn readme_and_skill_name_the_commands_that_take_or_return_secrets() {
    assert!(SKILL.lines().count() < 40);
    for (heading, mark) in [
        ("Takes a secret", "takes-secret="),
        ("Returns a secret", "gives-secret="),
    ] {
        let mut expected = BTreeSet::new();
        for line in include_str!("../api/operations.jsonl").lines() {
            let row: serde_json::Value = serde_json::from_str(line).unwrap();
            if row["marks"]
                .as_array()
                .unwrap()
                .iter()
                .any(|m| m.as_str().unwrap().starts_with(mark))
            {
                assert_eq!(row["access"], "write");
                expected.insert(row["command"].as_str().unwrap().to_owned());
            }
        }
        for doc in [README, SKILL] {
            let line = doc.lines().find(|line| line.starts_with(heading)).unwrap();
            let names: BTreeSet<_> = line
                .split('`')
                .skip(1)
                .step_by(2)
                .map(str::to_owned)
                .collect();
            assert_eq!(names, expected, "{heading}");
        }
    }
}
