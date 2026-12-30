use super::*;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Serialize, Deserialize)]
pub(super) struct Inventory {
    pub version: u8,
    pub files: BTreeMap<String, Entry>,
    pub kinds: BTreeMap<String, Vec<String>>,
    frames: BTreeMap<String, Reference>,
}
#[derive(Serialize, Deserialize)]
pub(super) struct Entry {
    pub key: String,
    pub source: Hash,
    pub profile: LanguageProfile,
    pub fingerprint: Hash,
}

fn valid(path: &str) -> bool {
    !path.contains(['\\', ':', '\0']) && path.split('/').all(|s| !matches!(s, "" | "." | ".."))
}
impl Inventory {
    pub fn tree(&self, files: &Files, path: &str) -> Result<DecodedTree> {
        let entry = self.files.get(path).ok_or_else(invalid)?;
        let codec = TreeCodec::new(&entry.profile, entry.fingerprint)?;
        require(hex_lower(&codec.key(entry.source)) == entry.key)?;
        let frame = *self.frames.get(&entry.key).ok_or_else(invalid)?;
        codec.decode(&files.frame(frame)?, entry.source, frame.digest)
    }

    pub fn prepare(
        files: &Files,
        old: Option<&Self>,
        inputs: Vec<SyntaxInput>,
    ) -> Result<(Self, usize)> {
        require(
            inputs.iter().all(|i| valid(&i.path))
                && inputs.windows(2).all(|w| w[0].path < w[1].path),
        )?;
        let mut inventory = Self {
            version: 1,
            files: BTreeMap::new(),
            kinds: BTreeMap::new(),
            frames: BTreeMap::new(),
        };
        let mut parsed = 0;
        let mut indexes = BTreeMap::new();
        let mut codecs = BTreeMap::new();
        for input in &inputs {
            let profile = &input.profile;
            let grammar = (
                &profile.language,
                &profile.grammar_package,
                input.fingerprint,
            );
            let codec = match codecs.entry(grammar) {
                std::collections::btree_map::Entry::Vacant(e) => {
                    e.insert(TreeCodec::new(profile, input.fingerprint)?)
                }
                std::collections::btree_map::Entry::Occupied(e) => e.into_mut(),
            };
            let source = hash(input.source.as_bytes());
            let key = hex_lower(&codec.key(source));
            let kinds = match indexes.entry(key.clone()) {
                std::collections::btree_map::Entry::Occupied(e) => e.into_mut(),
                std::collections::btree_map::Entry::Vacant(e) => {
                    let previous = old.and_then(|m| m.frames.get(&key)).copied();
                    let (frame, tree) =
                        materialize(files, codec, source, &input.source, previous, &mut parsed)?;
                    inventory.frames.insert(key.clone(), frame);
                    e.insert(
                        tree.tree
                            .nodes
                            .iter()
                            .map(|n| n.kind)
                            .collect::<BTreeSet<_>>(),
                    )
                }
            };
            for kind in kinds.iter() {
                inventory
                    .kinds
                    .entry((*kind).into())
                    .or_default()
                    .push(input.path.clone());
            }
            let mut profile = profile.clone();
            profile.capture_mappings.clear();
            profile.root_node_types.clear();
            profile.suffixes.clear();
            inventory.files.insert(
                input.path.clone(),
                Entry {
                    key,
                    source,
                    profile,
                    fingerprint: input.fingerprint,
                },
            );
        }
        Ok((inventory, parsed))
    }
}

fn materialize(
    files: &Files,
    codec: &TreeCodec<'_>,
    source: Hash,
    text: &str,
    previous: Option<Reference>,
    parsed: &mut usize,
) -> Result<(Reference, DecodedTree)> {
    if let Some(frame) = previous {
        match files.frame(frame) {
            Ok(bytes) => {
                if let Ok(tree) = codec.decode(&bytes, source, frame.digest) {
                    return Ok((frame, tree));
                }
            }
            Err(e) if recoverable(&e) => {}
            Err(e) => return Err(e),
        }
    }
    let built = codec.build(text)?;
    *parsed += 1;
    let tree = codec.decode(&built.bytes, source, built.checksum)?;
    Ok((files.install("tree", &built.bytes)?, tree))
}
