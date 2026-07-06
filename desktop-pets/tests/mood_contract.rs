use desktop_pets::behavior::mood::{
    EXHAUSTED_DWELL_MS, MOOD_DWELL_MS, Mood, MoodEngine, ResourceSample, combined_pressure,
};
use desktop_pets::pet::PetState;

fn sample(cpu: f32, memory: f32) -> ResourceSample {
    ResourceSample {
        cpu_percent: cpu,
        memory_percent: memory,
    }
}

#[test]
fn combined_pressure_weights_cpu_sixty_five_percent() {
    let score = combined_pressure(sample(80.0, 40.0));
    assert!((score - 0.66).abs() < 0.0001);
}

#[test]
fn sustained_absolute_overload_becomes_exhausted_after_dwell() {
    let mut engine = MoodEngine::with_seed(7);

    assert_eq!(engine.update(0, Ok(sample(96.0, 95.0))).mood, Mood::Calm);
    assert_ne!(
        engine
            .update(EXHAUSTED_DWELL_MS - 1, Ok(sample(96.0, 95.0)))
            .mood,
        Mood::Exhausted
    );
    let decision = engine.update(EXHAUSTED_DWELL_MS, Ok(sample(96.0, 95.0)));

    assert_eq!(decision.mood, Mood::Exhausted);
    assert_eq!(decision.animation, PetState::Failed);
}

#[test]
fn failed_metric_collection_falls_back_to_calm_animation() {
    let mut engine = MoodEngine::with_seed(11);

    let decision = engine.update(0, Err(()));

    assert_eq!(decision.mood, Mood::Calm);
    assert!(matches!(
        decision.animation,
        PetState::Idle | PetState::Waiting
    ));
}

#[test]
fn baseline_keeps_only_the_latest_fifteen_minutes() {
    let mut engine = MoodEngine::with_seed(13);
    engine.update(0, Ok(sample(20.0, 30.0)));
    engine.update(899_000, Ok(sample(25.0, 35.0)));
    assert_eq!(engine.baseline_len(), 2);

    engine.update(901_000, Ok(sample(25.0, 35.0)));

    assert_eq!(engine.baseline_len(), 2);
}

#[test]
fn random_events_are_deterministic_and_only_interrupt_low_pressure_moods() {
    let mut calm = MoodEngine::with_seed(17);
    calm.update(0, Ok(sample(5.0, 20.0)));
    let event_at = calm.next_random_event_at();
    let event = calm.update(event_at, Ok(sample(5.0, 20.0))).animation;
    assert!(matches!(
        event,
        PetState::Waving | PetState::Jumping | PetState::Review
    ));

    let mut overloaded = MoodEngine::with_seed(17);
    overloaded.update(0, Ok(sample(99.0, 99.0)));
    overloaded.update(EXHAUSTED_DWELL_MS, Ok(sample(99.0, 99.0)));
    let event_at = overloaded.next_random_event_at();
    let decision = overloaded.update(event_at, Ok(sample(99.0, 99.0)));
    assert_eq!(decision.animation, PetState::Failed);
}

#[test]
fn sustained_low_pressure_becomes_idle_resting() {
    let mut engine = MoodEngine::with_seed(19);
    engine.update(0, Ok(sample(5.0, 10.0)));
    engine.update(1_000, Ok(sample(5.0, 10.0)));
    engine.update(2_000, Ok(sample(5.0, 10.0)));
    engine.update(3_000, Ok(sample(5.0, 10.0)));

    let decision = engine.update(3_000 + MOOD_DWELL_MS, Ok(sample(5.0, 10.0)));

    assert_eq!(decision.mood, Mood::IdleResting);
    assert_eq!(decision.animation, PetState::Waiting);
}

#[test]
fn sudden_pressure_spike_becomes_startled() {
    let mut engine = MoodEngine::with_seed(23);
    engine.update(0, Ok(sample(5.0, 10.0)));

    let decision = engine.update(1_000, Ok(sample(80.0, 80.0)));

    assert_eq!(decision.mood, Mood::Startled);
    assert_eq!(decision.animation, PetState::Jumping);
}

#[test]
fn pressure_relief_becomes_celebrating() {
    let mut engine = MoodEngine::with_seed(29);
    engine.update(0, Ok(sample(90.0, 90.0)));

    let decision = engine.update(1_000, Ok(sample(5.0, 10.0)));

    assert_eq!(decision.mood, Mood::Celebrating);
    assert_eq!(decision.animation, PetState::Waving);
}

#[test]
fn random_low_pressure_event_can_be_curious() {
    let mut engine = MoodEngine::with_seed(31);
    engine.update(0, Ok(sample(5.0, 10.0)));

    let decision = engine.update(engine.next_random_event_at(), Ok(sample(5.0, 10.0)));

    assert_eq!(decision.mood, Mood::Curious);
    assert_eq!(decision.animation, PetState::Review);
}

#[test]
fn sustained_medium_pressure_becomes_tired() {
    let mut engine = MoodEngine::with_seed(37);
    engine.update(0, Ok(sample(60.0, 60.0)));
    engine.update(1_000, Ok(sample(60.0, 60.0)));
    engine.update(2_000, Ok(sample(60.0, 60.0)));
    engine.update(3_000, Ok(sample(60.0, 60.0)));

    let decision = engine.update(3_000 + MOOD_DWELL_MS, Ok(sample(60.0, 60.0)));

    assert_eq!(decision.mood, Mood::Tired);
    assert_eq!(decision.animation, PetState::Failed);
}
