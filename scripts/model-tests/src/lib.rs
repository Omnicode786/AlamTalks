#[path = "../../../src/cache_policy.rs"]
pub mod cache_policy;
// Fast checks of shared production models without compiling media backends.
#[path = "../../../src/local_pins.rs"]
pub mod local_pins;
#[path = "../../../src/recovery.rs"]
pub mod recovery;
#[path = "../../../src/workspace.rs"]
pub mod workspace;

#[cfg(test)]
mod persistence_tests {
    use super::workspace::*;

    #[test]
    fn workspace_json_preserves_identity_and_pinned_placement() {
        let key = ConversationKey {
            account: "1".into(),
            chat: "synthetic".into(),
        };
        let mut original = Workspace::default();
        original.detach(key).placement.always_on_top = true;
        let json = serde_json::to_vec(&original).unwrap();
        let restored: Workspace = serde_json::from_slice(&json).unwrap();
        assert_eq!(restored, original);
    }
}
