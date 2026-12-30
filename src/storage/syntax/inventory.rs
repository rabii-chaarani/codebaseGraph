use super::*;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Serialize, Deserialize)]
pub(super) struct Inventory {
    pub version: u8,
    pub files: Vec<Entry>,
    pub kinds: BTreeMap<String, Vec<usize>>,
    frames: BTreeMap<String, Reference>,
}
#[derive(Serialize, Deserialize)]
pub(super) struct Entry {
    pub path: String,
    pub key: String,
    pub source: Hash,
    #[serde(serialize_with = "stored_profile")]
    pub profile: LanguageProfile,
    pub fingerprint: Hash,
}

// The canonical D08 inventory stores an empty final array in each profile.
// Keep its bytes stable for the strict round-trip check and receipt digest.
fn stored_profile<S: serde::Serializer>(
    profile: &LanguageProfile,
    serializer: S,
) -> std::result::Result<S::Ok, S::Error> {
    #[derive(Serialize)]
    struct StoredProfile<'a> {
        #[serde(flatten)]
        profile: &'a LanguageProfile,
        capture_mappings: [(); 0],
    }
    StoredProfile {
        profile,
        capture_mappings: [],
    }
    .serialize(serializer)
}

fn valid(path: &str) -> bool {
    !path.contains(['\\', ':', '\0']) && path.split('/').all(|s| !matches!(s, "" | "." | ".."))
}
fn validate_paths(inputs: &[SyntaxInput]) -> Result<()> {
    require(
        inputs.iter().all(|i| valid(&i.path)) && inputs.windows(2).all(|w| w[0].path < w[1].path),
    )
}

impl Inventory {
    pub(super) fn frame_names(&self) -> impl Iterator<Item = String> + '_ {
        self.frames.values().map(|id| id.name("tree"))
    }
    pub fn validate(&self) -> Result<()> {
        require(self.version == 1 && self.files.windows(2).all(|p| p[0].path < p[1].path))?;
        for entry in &self.files {
            require(valid(&entry.path) && self.frames.contains_key(&entry.key))?;
        }
        for ids in self.kinds.values() {
            require(
                ids.last().is_some_and(|&last| last < self.files.len())
                    && ids.windows(2).all(|p| p[0] < p[1]),
            )?;
        }
        Ok(())
    }
    pub fn verify(&self, files: &Files) -> Result<()> {
        let mut keys = BTreeSet::new();
        let mut postings = BTreeMap::new();
        for (i, entry) in self.files.iter().enumerate() {
            keys.insert(&entry.key);
            index_kinds(&mut postings, i, &kinds(&self.tree(files, &entry.path)?));
        }
        require(keys.len() == self.frames.len() && self.kinds == postings)
    }
    pub fn entry(&self, path: &str) -> Result<&Entry> {
        let index = self
            .files
            .binary_search_by(|e| e.path.as_str().cmp(path))
            .map_err(|_| invalid())?;
        Ok(&self.files[index])
    }
    pub fn tree(&self, files: &Files, path: &str) -> Result<DecodedTree> {
        let entry = self.entry(path)?;
        let codec = TreeCodec::new(&entry.profile, entry.fingerprint)?;
        require(hex_lower(&codec.key(entry.source)) == entry.key)?;
        let frame = *self.frames.get(&entry.key).ok_or_else(invalid)?;
        codec.decode(&files.frame(frame)?, entry.source, frame.digest)
    }

    fn index(&mut self, input: &SyntaxInput, key: String, source: Hash, kinds: &BTreeSet<&str>) {
        index_kinds(&mut self.kinds, self.files.len(), kinds);
        let mut profile = input.profile.clone();
        profile.root_node_types.clear();
        profile.suffixes.clear();
        self.files.push(Entry {
            path: input.path.clone(),
            key,
            source,
            profile,
            fingerprint: input.fingerprint,
        });
    }
    pub fn prepare(
        files: &Files,
        old: Option<&Self>,
        inputs: Vec<SyntaxInput>,
    ) -> Result<(Self, usize)> {
        validate_paths(&inputs)?;
        let mut inventory = Self {
            version: 1,
            files: Vec::with_capacity(inputs.len()),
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
                    e.insert(kinds(&tree))
                }
            };
            inventory.index(input, key, source, kinds);
        }
        Ok((inventory, parsed))
    }
}

fn kinds(tree: &DecodedTree) -> BTreeSet<&'static str> {
    tree.tree.nodes.iter().map(|n| n.kind).collect()
}

fn index_kinds(postings: &mut BTreeMap<String, Vec<usize>>, i: usize, kinds: &BTreeSet<&str>) {
    for &kind in kinds {
        postings.entry(kind.into()).or_default().push(i);
    }
}

fn reuse(
    files: &Files,
    codec: &TreeCodec<'_>,
    source: Hash,
    frame: Reference,
) -> Result<Option<DecodedTree>> {
    match files.frame(frame) {
        Ok(bytes) => Ok(codec.decode(&bytes, source, frame.digest).ok()),
        Err(e) if recoverable(&e) => Ok(None),
        Err(e) => Err(e),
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
        if let Some(tree) = reuse(files, codec, source, frame)? {
            return Ok((frame, tree));
        }
    }
    let built = codec.build(text)?;
    *parsed += 1;
    let frame = files.install("tree", &built.bytes, previous)?;
    let tree = codec.decode(&files.frame(frame)?, source, built.checksum)?;
    Ok((frame, tree))
}
