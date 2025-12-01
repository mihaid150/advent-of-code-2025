use std::{fs, path::PathBuf};


#[derive(Debug, Copy, Clone)]
pub enum InputKind {
    Real,
    Sample,
}

impl InputKind {
    fn as_str(self) -> &'static str {
        match self {
            InputKind::Real => "real",
            InputKind::Sample => "sample",
        }
    }
}

pub fn read_input_file(day: u8, part: u8, kind: InputKind) -> String {
    // 1) locate the workspace root (parent of this crate's Cargo.toml)
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let workspace_root = manifest_dir
        .parent()
        .expect("Could not get parent of workspace root");
    
    // 2) build the exact filename
    let filename = format!("day_{:02}_part_{}_{}.txt", day, part, kind.as_str());
    
    // 3) construct the full path
    let path = workspace_root.join("input").join(&filename);
    
    // 4) read or panic with the full path in the message
    fs::read_to_string(&path)
        .unwrap_or_else(|err| panic!("Could not read {}: {}", path.display(), err))
}
