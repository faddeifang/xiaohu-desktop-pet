use rand::seq::SliceRandom;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum DialogueKind {
    Startup,
    Click,
    Hover,
    DragEnd,
    Menu,
}

impl DialogueKind {
    fn file_name(self) -> &'static str {
        match self {
            Self::Startup => "startup.txt",
            Self::Click => "click.txt",
            Self::Hover => "hover.txt",
            Self::DragEnd => "drag_end.txt",
            Self::Menu => "menu.txt",
        }
    }
}

#[derive(Debug)]
pub struct DialogueBook {
    lines: HashMap<DialogueKind, Vec<String>>,
}

impl DialogueBook {
    pub fn load(root: impl Into<PathBuf>) -> Self {
        let root = root.into();
        let mut lines = HashMap::new();
        for kind in [
            DialogueKind::Startup,
            DialogueKind::Click,
            DialogueKind::Hover,
            DialogueKind::DragEnd,
            DialogueKind::Menu,
        ] {
            lines.insert(kind, read_lines(&root.join(kind.file_name())));
        }
        Self { lines }
    }

    pub fn random_line(&self, kind: DialogueKind) -> Option<String> {
        let mut rng = rand::thread_rng();
        self.lines.get(&kind)?.choose(&mut rng).cloned()
    }
}

fn read_lines(path: &Path) -> Vec<String> {
    fs::read_to_string(path)
        .map(|raw| {
            raw.lines()
                .map(str::trim)
                .filter(|line| !line.is_empty())
                .map(ToOwned::to_owned)
                .collect()
        })
        .unwrap_or_default()
}
