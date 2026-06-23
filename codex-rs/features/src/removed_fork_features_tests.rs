use crate::Feature;
use crate::Features;
use crate::Stage;
use pretty_assertions::assert_eq;
use strum::IntoEnumIterator;

#[test]
fn removed_fork_feature_variants_stay_absent() {
    let feature_names = Feature::iter()
        .map(|feature| format!("{feature:?}"))
        .collect::<Vec<_>>();
    let removed_feature_names = feature_names
        .iter()
        .filter(|name| {
            matches!(
                name.as_str(),
                "RemoteModels"
                    | "UseLegacyLandlock"
                    | "LegacyMultiAgentV1"
                    | "LegacyShellCompat"
                    | "Sqlite"
                    | "WindowsSandbox"
                    | "WindowsSandboxElevated"
            )
        })
        .collect::<Vec<_>>();

    assert_eq!(removed_feature_names, Vec::<&String>::new());
}

#[test]
fn fork_web_search_feature_flags_stay_disabled_or_removed() {
    let features = Features::with_defaults();

    assert_eq!(Feature::WebSearchRequest.stage(), Stage::Deprecated);
    assert_eq!(Feature::WebSearchCached.stage(), Stage::Deprecated);
    assert_eq!(Feature::SearchTool.stage(), Stage::Removed);
    assert_eq!(features.enabled(Feature::WebSearchRequest), false);
    assert_eq!(features.enabled(Feature::WebSearchCached), false);
    assert_eq!(features.enabled(Feature::SearchTool), false);
}
