//! Real tests of `Failure::new`: an envelope built whole with every field the
//! catalogue derives, written as JSON, rendered and chained, and salvaged by
//! `Failure::or_fallback`; and its refusals, each a declared cause of
//! `wisent_errors.envelope.build`: what the refusal says, the cause it names,
//! and that `Failure::or_fallback` records the same cause instead of refusing.
//!
//!   kompilator test --package-dir rust --test envelope

#[path = "../support/names.rs"]
mod names;

use wisent_errors::{Code, Failure, Invalid};

fn refusal(point: &str, service: &str) -> Invalid {
    match Failure::new(point, Code::Refused, service) {
        Err(invalid) => invalid,
        Ok(built) => panic!("{point:?} / {service:?} was accepted: {}", built.to_json()),
    }
}

fn an_envelope_is_built_with_the_fields_the_catalogue_derives() {
    let point = format!("{}.fleet.enroll", names::PROGRAM);
    let service = names::PROGRAM;
    let below = Failure::new("registry.read", Code::NotFound, "registry")
        .expect("a valid envelope")
        .detail("no key fleet/example-host");
    let built = Failure::new(&format!(" {} ", point), Code::InfraDown, &format!(" {} ", service))
        .expect("a valid envelope")
        .impact("  ")
        .detail(" connect ECONNREFUSED 192.0.2.10:9 ")
        .remedy("start the registry on example-host")
        .caused_by(below)
        .with_context("host", "example-host");
    let json = format!(r#"{{"failure_point":"{point}","error_code":"infra_down","service":"{service}","impact":null,"severity":"critical","retryable":true,"outage":true,"detail":"connect ECONNREFUSED 192.0.2.10:9","remedy":"start the registry on example-host","cause":{{"failure_point":"registry.read","error_code":"not_found","service":"registry","impact":null,"severity":"warning","retryable":false,"outage":false,"detail":"no key fleet/example-host","remedy":null}},"context":{{"host":"example-host"}}}}"#);
    assert_eq!(built.to_json(), json);
    assert_eq!(built.render(), format!("infrastructure we depend on is unreachable — our failure; retry later {json}"));
    assert_eq!(
        built.chain(),
        vec![format!("{point} [infra_down] connect ECONNREFUSED 192.0.2.10:9"), "registry.read [not_found] no key fleet/example-host".to_owned()]
    );
}

fn a_malformed_envelope_on_an_error_path_is_salvaged_with_its_gaps_recorded() {
    assert_eq!(
        Failure::or_fallback("  ", Code::Refused, "").to_json(),
        r#"{"failure_point":"unknown","error_code":"refused","service":"unknown","impact":null,"severity":"warning","retryable":false,"outage":false,"detail":null,"remedy":null,"context":{"wisent_errors.failure_point":"absent","wisent_errors.service":"absent"}}"#
    );
}

fn an_empty_point_is_refused() {
    let service = names::PROGRAM;
    let invalid = refusal("   ", service);
    assert_eq!(invalid.cause().id, "failure-point-absent");
    assert_eq!(
        invalid.to_string(),
        format!("building the failure envelope of service {service}: the failure point is empty, so the envelope would not say where it broke; observed: failure_point \"   \", nothing once the whitespace around it is trimmed; fix: pass the dotted lowercase path of the step that failed, as in '{service}.fleet.enroll'; on an error path build it with Failure::or_fallback, which records the gap in context instead of refusing")
    );
}

fn an_empty_segment_is_refused() {
    let service = names::PROGRAM;
    let point = format!("{service}..enroll");
    let invalid = refusal(&point, service);
    assert_eq!(invalid.cause().id, "failure-point-segment-empty");
    assert_eq!(
        invalid.to_string(),
        format!("building the failure envelope of service {service}: segment 2 of the failure point \"{point}\" is empty: two dots stand together, or a dot opens or ends it; observed: segments [\"{service}\",\"\",\"enroll\"]; fix: drop the extra dot, so every segment between dots holds a name, as '{service}.enroll'; on an error path build it with Failure::or_fallback")
    );
}

fn a_segment_starting_with_no_letter_is_refused() {
    let name = crate::product_router_name!();
    let program = crate::product_router_program!();
    let point = format!("{name}.dispatch");
    let invalid = refusal(&point, program);
    assert_eq!(invalid.cause().id, "failure-point-segment-start");
    assert_eq!(
        invalid.to_string(),
        format!("building the failure envelope of service {program}: segment 1 of the failure point \"{point}\", \"{name}\", starts with \"B\", and a segment starts with a lowercase letter; observed: segments [\"{name}\",\"dispatch\"]; fix: start the segment with a lowercase letter, as '{program}.dispatch'; on an error path build it with Failure::or_fallback")
    );
}

fn a_character_outside_the_grammar_is_refused() {
    let service = names::PROGRAM;
    let point = format!("{service}.fleet enroll");
    let invalid = refusal(&point, service);
    assert_eq!(invalid.cause().id, "failure-point-character");
    assert_eq!(
        invalid.to_string(),
        format!("building the failure envelope of service {service}: segment 2 of the failure point \"{point}\", \"fleet enroll\", holds \" \", which is not a lowercase letter, a digit, '-' or '_'; observed: segments [\"{service}\",\"fleet enroll\"]; fix: write the point in lowercase letters, digits and single '-' or '_', as '{service}.fleet-enroll'; on an error path build it with Failure::or_fallback")
    );
}

fn a_dangling_separator_is_refused() {
    let service = names::PROGRAM;
    let point = format!("{service}.fleet-");
    let invalid = refusal(&point, service);
    assert_eq!(invalid.cause().id, "failure-point-separator");
    assert_eq!(
        invalid.to_string(),
        format!("building the failure envelope of service {service}: segment 2 of the failure point \"{point}\", \"fleet-\", ends with a separator or holds two together, and '-' and '_' only join two words; observed: segments [\"{service}\",\"fleet-\"]; fix: keep one '-' or '_' between two words of a segment, as '{service}.fleet'; on an error path build it with Failure::or_fallback")
    );
    let fallback = Failure::or_fallback(&point, Code::Refused, service);
    assert_eq!(fallback.context.get("wisent_errors.failure_point_cause").map(String::as_str), Some("failure-point-separator"));
}

fn an_empty_service_is_refused() {
    let service = names::PROGRAM;
    let point = format!("{service}.fleet.enroll");
    let invalid = refusal(&point, " ");
    assert_eq!(invalid.cause().id, "service-absent");
    assert_eq!(
        invalid.to_string(),
        format!("building the failure envelope at {point}: the service is empty, so the envelope would not say which component failed; observed: service \" \", nothing once the whitespace around it is trimmed; fix: pass the name of the component raising it, as in '{service}'; on an error path build it with Failure::or_fallback, which records the gap in context")
    );
}

/// Every failure that was not an outage once rendered as a policy
/// refusal of the request or its credentials. Each code says its own summary
/// and whose it is, and only `refused` names a policy.
fn each_code_renders_its_own_summary_and_whose_it_is() {
    let service = names::PROGRAM;
    let point = format!("{service}.fleet.enroll");
    let lines = [
        (Code::Config, "our deployment configuration is incomplete or wrong — our failure; retrying will not help"),
        (Code::Auth, "the credentials this command used were rejected — the credentials the request presented; retrying will not help"),
        (Code::NotFound, "what the command asked for is not there — what the request named; retrying will not help"),
        (Code::RateLimit, "an upstream is throttling us — the pace of the requests, not their content; retry later"),
        (Code::Unanswered, "an upstream did not answer — our failure; retry later"),
        (Code::InfraDown, "infrastructure we depend on is unreachable — our failure; retry later"),
        (Code::Refused, "an explicit policy refused this command — a rule we wrote, not the request's credentials; retrying will not help"),
        (Code::Unknown, "the command failed and we could not attribute the failure — not yet attributed to either side; retrying will not help"),
    ];
    assert_eq!(lines.len(), Code::ALL.len(), "a code without its rendered line");
    for (code, line) in lines {
        let built = Failure::new(&point, code, service).expect("a valid envelope");
        assert_eq!(built.render(), format!("{line} {}", built.to_json()), "{}", code.as_str());
    }
}

#[test]
fn envelope_build_refuses_what_it_cannot_do_and_does_the_rest() {
    an_empty_point_is_refused();
    an_empty_segment_is_refused();
    a_segment_starting_with_no_letter_is_refused();
    a_character_outside_the_grammar_is_refused();
    a_dangling_separator_is_refused();
    an_empty_service_is_refused();
    an_envelope_is_built_with_the_fields_the_catalogue_derives();
    a_malformed_envelope_on_an_error_path_is_salvaged_with_its_gaps_recorded();
    each_code_renders_its_own_summary_and_whose_it_is();
}
