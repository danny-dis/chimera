use ghost_research::confirmation_registry::*;
use ghost_research::identity::artifact_digest;
use ghost_storage::StableLock;

fn digest(label: &str) -> ghost_research::contracts::Digest {
    artifact_digest(label.as_bytes())
}

fn split(label: &str) -> SplitIdentity {
    SplitIdentity {
        split_digest: digest(label),
        source_digests: vec![digest(&format!("source-{label}"))],
        task_families: vec![format!("family-{label}")],
        case_ids: vec![format!("case-{label}")],
    }
}

fn manifest() -> AdmissionManifest {
    AdmissionManifest {
        schema_version: 1,
        benchmark_digest: digest("benchmark"),
        bundle_digest: digest("bundle"),
        exploration: split("exploration"),
        selection: split("selection"),
        confirmation: split("confirmation"),
        evidence_kind: EvidenceKind::FixtureConformance,
        provenance: Provenance {
            creator: "fixture-author".into(),
            known_fixture: true,
            human_exposed: true,
            optimizer_exposed: false,
            external_prior_use: PriorUse::Unknown,
        },
    }
}

fn session(campaign: &str) -> FrozenSession {
    FrozenSession {
        schema_version: 1,
        admission_digest: manifest().digest().unwrap(),
        study_id: "study-1".into(),
        campaign_id: campaign.into(),
        baseline_digest: digest("baseline"),
        finalist_digest: digest("finalist"),
        evaluator_digest: digest("evaluator"),
        policy_digest: digest("policy"),
        schedule: vec![
            ScheduledAccess {
                attempt_id: "baseline-confirm".into(),
                phase: AccessPhase::Confirmation,
                role: CandidateRole::Baseline,
            },
            ScheduledAccess {
                attempt_id: "finalist-confirm".into(),
                phase: AccessPhase::Confirmation,
                role: CandidateRole::Finalist,
            },
            ScheduledAccess {
                attempt_id: "reconstruct".into(),
                phase: AccessPhase::Reconstruction,
                role: CandidateRole::Finalist,
            },
        ],
    }
}

#[test]
fn crash_after_reservation_is_consumed_without_exposure_or_replay() {
    let root = tempfile::tempdir().unwrap();
    let registry = Registry::open(root.path(), 1_000_000).unwrap();
    let frozen = session("campaign-1");
    registry.reserve(manifest(), frozen.clone()).unwrap();
    drop(registry);
    let registry = Registry::open(root.path(), 1_000_000).unwrap();
    let status = registry.status().unwrap();
    assert_eq!(status.entries.len(), 1);
    assert!(!status.entries[0].exposed);
    assert!(status.entries[0].consumed);
    assert!(registry.reserve(manifest(), frozen).is_err());
    assert!(registry.reserve(manifest(), session("campaign-2")).is_err());
}

#[test]
fn relabeling_split_family_campaign_and_bundle_cannot_hide_source_reuse() {
    let root = tempfile::tempdir().unwrap();
    let registry = Registry::open(root.path(), 1_000_000).unwrap();
    registry.reserve(manifest(), session("campaign-1")).unwrap();
    let mut relabeled = manifest();
    relabeled.bundle_digest = digest("new-bundle");
    relabeled.benchmark_digest = digest("new-benchmark");
    relabeled.confirmation.split_digest = digest("new-split");
    relabeled.confirmation.task_families = vec!["new-family".into()];
    let mut frozen = session("campaign-2");
    frozen.admission_digest = relabeled.digest().unwrap();
    assert!(registry.reserve(relabeled, frozen).is_err());
}

#[test]
fn family_reuse_alone_is_rejected_even_with_changed_content() {
    let root = tempfile::tempdir().unwrap();
    let registry = Registry::open(root.path(), 1_000_000).unwrap();
    registry.reserve(manifest(), session("campaign-1")).unwrap();
    let mut other = manifest();
    other.bundle_digest = digest("other-bundle");
    other.confirmation.split_digest = digest("other-split");
    other.confirmation.source_digests = vec![digest("changed-source")];
    let mut frozen = session("campaign-2");
    frozen.admission_digest = other.digest().unwrap();
    assert!(registry.reserve(other, frozen).is_err());
}

#[test]
fn source_and_family_overlap_inside_admission_are_independently_rejected() {
    let root = tempfile::tempdir().unwrap();
    let registry = Registry::open(root.path(), 1_000_000).unwrap();
    let mut sources = manifest();
    sources.confirmation.source_digests = sources.exploration.source_digests.clone();
    assert!(registry.reserve(sources, session("campaign-1")).is_err());
    let mut families = manifest();
    families.confirmation.task_families = families.selection.task_families.clone();
    assert!(registry.reserve(families, session("campaign-1")).is_err());
    assert!(registry.status().unwrap().entries.is_empty());
}

#[test]
fn only_frozen_schedule_can_expose_and_reconstruct() {
    let root = tempfile::tempdir().unwrap();
    let registry = Registry::open(root.path(), 1_000_000).unwrap();
    let frozen = session("campaign-1");
    let id = frozen.digest().unwrap();
    registry.reserve(manifest(), frozen.clone()).unwrap();
    assert!(registry
        .begin_access(
            "campaign-1",
            &id,
            "reconstruct",
            &frozen.finalist_digest,
            AccessPhase::Reconstruction
        )
        .is_err());
    assert!(registry
        .begin_access(
            "campaign-1",
            &id,
            "baseline-confirm",
            &digest("edited-finalist"),
            AccessPhase::Confirmation
        )
        .is_err());
    for (attempt, candidate, phase) in [
        (
            "baseline-confirm",
            &frozen.baseline_digest,
            AccessPhase::Confirmation,
        ),
        (
            "finalist-confirm",
            &frozen.finalist_digest,
            AccessPhase::Confirmation,
        ),
        (
            "reconstruct",
            &frozen.finalist_digest,
            AccessPhase::Reconstruction,
        ),
    ] {
        let grant = registry
            .begin_access("campaign-1", &id, attempt, candidate, phase)
            .unwrap();
        assert!(!grant.scientific_evidence_eligible);
        assert_eq!(grant.bundle_digest, manifest().bundle_digest);
        assert!(registry
            .begin_access("campaign-1", &id, attempt, candidate, phase)
            .is_err());
        registry
            .finish_access("campaign-1", &id, attempt, true)
            .unwrap();
    }
    assert!(registry.status().unwrap().entries[0].exposed);
    assert!(registry
        .begin_access(
            "campaign-1",
            &id,
            "adaptive-extra",
            &frozen.finalist_digest,
            AccessPhase::Confirmation
        )
        .is_err());
    assert!(registry
        .begin_access(
            "campaign-1",
            &id,
            "baseline-confirm",
            &frozen.baseline_digest,
            AccessPhase::Confirmation
        )
        .is_err());
    let mut edited = frozen;
    edited.finalist_digest = digest("adaptive-finalist");
    assert!(registry
        .begin_access(
            "campaign-1",
            &edited.digest().unwrap(),
            "reconstruct",
            &edited.finalist_digest,
            AccessPhase::Reconstruction
        )
        .is_err());
}

#[test]
fn interrupted_access_blocks_all_later_access_and_failed_confirmation_ends_session() {
    for complete_as_failure in [false, true] {
        let root = tempfile::tempdir().unwrap();
        let registry = Registry::open(root.path(), 1_000_000).unwrap();
        let frozen = session("campaign-1");
        let id = frozen.digest().unwrap();
        registry.reserve(manifest(), frozen.clone()).unwrap();
        registry
            .begin_access(
                "campaign-1",
                &id,
                "baseline-confirm",
                &frozen.baseline_digest,
                AccessPhase::Confirmation,
            )
            .unwrap();
        if complete_as_failure {
            registry
                .finish_access("campaign-1", &id, "baseline-confirm", false)
                .unwrap();
        }
        drop(registry);
        let registry = Registry::open(root.path(), 1_000_000).unwrap();
        assert!(registry
            .begin_access(
                "campaign-1",
                &id,
                "baseline-confirm",
                &frozen.baseline_digest,
                AccessPhase::Confirmation
            )
            .is_err());
        assert!(registry
            .begin_access(
                "campaign-1",
                &id,
                "finalist-confirm",
                &frozen.finalist_digest,
                AccessPhase::Confirmation
            )
            .is_err());
    }
}

#[test]
fn known_fixture_or_exposure_cannot_claim_unseen_confirmation() {
    let root = tempfile::tempdir().unwrap();
    let registry = Registry::open(root.path(), 1_000_000).unwrap();
    let mut fixture = manifest();
    fixture.evidence_kind = EvidenceKind::ConfirmatoryStudy;
    fixture.provenance.external_prior_use = PriorUse::KnownUnused;
    fixture.provenance.human_exposed = false;
    assert!(registry.reserve(fixture, session("campaign-1")).is_err());
    registry.record_human_exposure(manifest()).unwrap();
    assert!(registry.status().unwrap().entries[0].human_exposed);
    assert!(registry.reserve(manifest(), session("campaign-2")).is_err());
}

#[test]
fn registry_corruption_unknown_duplicate_fields_and_oversize_fail_closed() {
    let root = tempfile::tempdir().unwrap();
    let registry = Registry::open(root.path(), 1_000_000).unwrap();
    registry.reserve(manifest(), session("campaign-1")).unwrap();
    let path = root.path().join("confirmation-registry/registry.json");
    let original = std::fs::read(&path).unwrap();
    let mut unknown: serde_json::Value = serde_json::from_slice(&original).unwrap();
    unknown["entries"][0]["unexpected"] = true.into();
    for corrupt in [
        b"{".to_vec(),
        b"{\"schema_version\":1,\"schema_version\":1,\"entries\":[]}".to_vec(),
        serde_json::to_vec(&unknown).unwrap(),
        vec![b' '; 1_000_001],
    ] {
        std::fs::write(&path, corrupt).unwrap();
        assert!(registry.status().is_err());
        assert!(registry.reserve(manifest(), session("campaign-2")).is_err());
    }
    std::fs::write(&path, &original).unwrap();
    let mut invalid: serde_json::Value = serde_json::from_slice(&original).unwrap();
    invalid["entries"][0]["exposed"] = true.into();
    std::fs::write(&path, serde_json::to_vec(&invalid).unwrap()).unwrap();
    assert!(registry.status().is_err());
}

#[test]
fn stable_lock_prevents_concurrent_reservation_but_not_read_only_status() {
    let root = tempfile::tempdir().unwrap();
    let registry = Registry::open(root.path(), 1_000_000).unwrap();
    let lock =
        StableLock::try_acquire(&root.path().join("confirmation-registry/.registry.lock")).unwrap();
    assert!(registry.reserve(manifest(), session("campaign-1")).is_err());
    let status = Registry::open_read_only(root.path(), 1_000_000).unwrap();
    assert!(status.status().unwrap().entries.is_empty());
    assert!(status.reserve(manifest(), session("campaign-1")).is_err());
    drop(lock);
    registry.reserve(manifest(), session("campaign-1")).unwrap();
}

#[test]
fn unsafe_or_adaptive_schedules_and_manifest_schema_are_rejected() {
    let root = tempfile::tempdir().unwrap();
    let registry = Registry::open(root.path(), 1_000_000).unwrap();
    let mut invalid = session("campaign-1");
    invalid.schedule.swap(0, 2);
    assert!(registry.reserve(manifest(), invalid).is_err());
    let mut invalid = session("campaign-1");
    invalid.schedule[1].attempt_id = invalid.schedule[0].attempt_id.clone();
    assert!(registry.reserve(manifest(), invalid).is_err());
    let mut value = serde_json::to_value(manifest()).unwrap();
    value["provenance"]["unseen_override"] = true.into();
    assert!(AdmissionManifest::parse(&serde_json::to_vec(&value).unwrap(), 100_000).is_err());
    assert!(AdmissionManifest::parse(b"{}", 1).is_err());
}

#[test]
fn read_only_missing_registry_has_no_filesystem_side_effects() {
    let root = tempfile::tempdir().unwrap();
    let absent = root.path().join("absent");
    let registry = Registry::open_read_only(&absent, 1_000_000).unwrap();
    assert!(registry.status().unwrap().entries.is_empty());
    assert!(registry.reserve(manifest(), session("campaign-1")).is_err());
    assert!(registry.record_human_exposure(manifest()).is_err());
    assert!(!absent.exists());
}

#[test]
fn admission_identity_mismatch_and_failed_publication_preserve_evidence() {
    let root = tempfile::tempdir().unwrap();
    let registry = Registry::open(root.path(), 1_000_000).unwrap();
    let directory = root.path().join("confirmation-registry");
    let foreign = directory.join(".registry.foreign.tmp");
    std::fs::write(&foreign, b"foreign evidence").unwrap();
    let mut frozen = session("campaign-1");
    frozen.admission_digest = digest("not-the-admission");
    assert!(registry.reserve(manifest(), frozen).is_err());
    assert!(registry.status().unwrap().entries.is_empty());
    registry.reserve(manifest(), session("campaign-1")).unwrap();
    let path = directory.join("registry.json");
    let original = std::fs::read(&path).unwrap();
    let limited = Registry::open(root.path(), original.len()).unwrap();
    let frozen = session("campaign-1");
    assert!(limited
        .begin_access(
            "campaign-1",
            &frozen.digest().unwrap(),
            "baseline-confirm",
            &frozen.baseline_digest,
            AccessPhase::Confirmation
        )
        .is_err());
    assert_eq!(std::fs::read(&path).unwrap(), original);
    assert_eq!(std::fs::read(&foreign).unwrap(), b"foreign evidence");
}

#[test]
fn registry_directory_or_non_directory_ancestor_is_not_treated_as_absent() {
    let root = tempfile::tempdir().unwrap();
    let registry = Registry::open(root.path(), 1_000_000).unwrap();
    let path = root.path().join("confirmation-registry/registry.json");
    std::fs::create_dir(&path).unwrap();
    assert!(registry.status().is_err());
    assert!(Registry::open_read_only(root.path(), 1_000_000).is_err());
    let blocker = root.path().join("blocker");
    std::fs::write(&blocker, b"preserve").unwrap();
    assert!(Registry::open_read_only(blocker.join("child"), 1_000_000).is_err());
    assert_eq!(std::fs::read(&blocker).unwrap(), b"preserve");
}
