use crate::easter_egg::{
    EasterEggDefinition, EASTER_EGG_DEFINITIONS, FINAL_EGG_DIALOGUE, FINAL_EGG_NAME,
};
use crate::easter_egg_progress::{
    EasterEggProgress, EasterEggProgressError, EasterEggProgressStore,
};
use crate::settings::AppConfig;

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum EasterEggFeedbackKind {
    Regular,
    Final,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EasterEggFeedback {
    pub kind: EasterEggFeedbackKind,
    pub title: String,
    pub dialogue: String,
}

pub struct EasterEggRuntime {
    store: EasterEggProgressStore,
    progress: EasterEggProgress,
}

impl EasterEggRuntime {
    pub fn new(store: EasterEggProgressStore) -> Self {
        let progress = EasterEggProgress::load(&store);
        Self { store, progress }
    }

    pub fn progress(&self) -> &EasterEggProgress {
        &self.progress
    }

    pub fn store_path(&self) -> &std::path::Path {
        self.store.path()
    }

    pub fn discover_easter_egg(
        &mut self,
        config: &AppConfig,
        id: &str,
    ) -> Result<Vec<EasterEggFeedback>, EasterEggProgressError> {
        let Some(definition) = EASTER_EGG_DEFINITIONS
            .iter()
            .find(|definition| definition.id == id)
        else {
            return Err(EasterEggProgressError::InvalidId(id.to_owned()));
        };

        let snapshot = self.progress.clone();
        let first_discovery = self.progress.discover(id)?;
        if !first_discovery {
            return Ok(Vec::new());
        }

        let mut feedback = vec![build_regular_feedback(config, definition)];
        if self.progress.all_regular_discovered() && !self.progress.final_reward_shown() {
            self.progress.mark_final_reward_shown();
            if let Err(err) = self.save_progress() {
                self.progress = snapshot;
                return Err(EasterEggProgressError::SaveFailed(err.to_string()));
            }
            feedback.push(EasterEggFeedback {
                kind: EasterEggFeedbackKind::Final,
                title: config.render_dialogue(FINAL_EGG_NAME),
                dialogue: config.render_dialogue(FINAL_EGG_DIALOGUE),
            });
            return Ok(feedback);
        }

        if let Err(err) = self.save_progress() {
            self.progress = snapshot;
            return Err(EasterEggProgressError::SaveFailed(err.to_string()));
        }
        Ok(feedback)
    }

    pub fn save_progress(&self) -> std::io::Result<()> {
        self.progress.save(&self.store)
    }
}

fn build_regular_feedback(
    config: &AppConfig,
    definition: &EasterEggDefinition,
) -> EasterEggFeedback {
    EasterEggFeedback {
        kind: EasterEggFeedbackKind::Regular,
        title: config.render_dialogue(&format!("发现彩蛋「{}」", definition.name)),
        dialogue: config.render_dialogue(definition.dialogue),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    struct TempScope {
        dir: std::path::PathBuf,
    }

    impl TempScope {
        fn new() -> Self {
            let unique = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .expect("time should move forward")
                .as_nanos();
            let dir = std::env::temp_dir().join(format!("xiaohu-pet-runtime-{unique}"));
            fs::create_dir_all(&dir).expect("create temp dir");
            Self { dir }
        }

        fn store(&self) -> EasterEggProgressStore {
            EasterEggProgressStore::with_path(self.dir.join("easter_eggs.json"))
        }
    }

    impl Drop for TempScope {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.dir);
        }
    }

    fn config() -> AppConfig {
        AppConfig::default()
    }

    #[test]
    fn first_discovery_creates_feedback_and_saves_progress() {
        let scope = TempScope::new();
        let mut runtime = EasterEggRuntime::new(scope.store());
        let feedbacks = runtime
            .discover_easter_egg(&config(), EASTER_EGG_DEFINITIONS[0].id)
            .unwrap();

        assert_eq!(feedbacks.len(), 1);
        assert!(matches!(feedbacks[0].kind, EasterEggFeedbackKind::Regular));
        assert!(scope.store().path().exists());
    }

    #[test]
    fn repeated_discovery_produces_no_feedback() {
        let scope = TempScope::new();
        let mut runtime = EasterEggRuntime::new(scope.store());
        assert!(!runtime
            .discover_easter_egg(&config(), EASTER_EGG_DEFINITIONS[0].id)
            .unwrap()
            .is_empty());
        assert!(runtime
            .discover_easter_egg(&config(), EASTER_EGG_DEFINITIONS[0].id)
            .unwrap()
            .is_empty());
    }

    #[test]
    fn invalid_id_produces_no_feedback() {
        let scope = TempScope::new();
        let mut runtime = EasterEggRuntime::new(scope.store());
        assert!(runtime.discover_easter_egg(&config(), "bad-id").is_err());
    }

    #[test]
    fn tenth_egg_does_not_trigger_final_feedback() {
        let scope = TempScope::new();
        let mut runtime = EasterEggRuntime::new(scope.store());
        for definition in EASTER_EGG_DEFINITIONS.iter().take(10) {
            assert!(!runtime
                .discover_easter_egg(&config(), definition.id)
                .unwrap()
                .is_empty());
        }
        assert!(!runtime.progress().all_regular_discovered());
        assert!(!runtime.progress().final_reward_shown());
    }

    #[test]
    fn eleventh_egg_triggers_final_feedback_once() {
        let scope = TempScope::new();
        let mut runtime = EasterEggRuntime::new(scope.store());
        for definition in EASTER_EGG_DEFINITIONS.iter().take(10) {
            runtime
                .discover_easter_egg(&config(), definition.id)
                .unwrap();
        }
        let final_feedbacks = runtime
            .discover_easter_egg(&config(), EASTER_EGG_DEFINITIONS[10].id)
            .unwrap();
        assert_eq!(final_feedbacks.len(), 2);
        assert!(matches!(
            final_feedbacks[0].kind,
            EasterEggFeedbackKind::Regular
        ));
        assert!(matches!(
            final_feedbacks[1].kind,
            EasterEggFeedbackKind::Final
        ));
        assert!(runtime.progress().final_reward_shown());
        assert!(runtime
            .discover_easter_egg(&config(), EASTER_EGG_DEFINITIONS[10].id)
            .unwrap()
            .is_empty());
    }

    #[test]
    fn feedback_text_uses_dialogue_rendering() {
        let mut cfg = config();
        cfg.general.pet_name = crate::settings::PetName::Sensen;
        let scope = TempScope::new();
        let mut runtime = EasterEggRuntime::new(scope.store());
        let feedback = runtime
            .discover_easter_egg(&cfg, EASTER_EGG_DEFINITIONS[0].id)
            .unwrap()
            .pop()
            .unwrap();
        assert!(feedback.title.contains("发现彩蛋"));
        assert!(feedback.dialogue.contains("耳朵"));
    }

    #[test]
    fn reload_sees_updates_immediately() {
        let scope = TempScope::new();
        let store = scope.store();
        let mut runtime = EasterEggRuntime::new(store.clone());
        runtime
            .discover_easter_egg(&config(), EASTER_EGG_DEFINITIONS[0].id)
            .unwrap();
        let reloaded = EasterEggProgress::load(&store);
        assert!(reloaded.is_discovered(EASTER_EGG_DEFINITIONS[0].id));
    }

    #[test]
    fn save_failure_is_reported_and_not_persisted() {
        let scope = TempScope::new();
        let blocking_path = scope.dir.join("easter_eggs.json");
        fs::create_dir_all(&blocking_path).unwrap();
        let store = EasterEggProgressStore::with_path(blocking_path);
        let mut runtime = EasterEggRuntime::new(store);

        let result = runtime.discover_easter_egg(&config(), EASTER_EGG_DEFINITIONS[0].id);
        assert!(matches!(result, Err(EasterEggProgressError::SaveFailed(_))));
        assert!(!runtime
            .progress()
            .is_discovered(EASTER_EGG_DEFINITIONS[0].id));
    }
}
