use katana_render_contract::{
    DiagramKind, RenderError, RenderInput, RenderKind, RenderOutput, Renderer,
};
use serde_json::json;

#[test]
fn public_renderer_trait_and_error_are_usable_from_an_independent_crate() {
    fn render(renderer: &dyn Renderer, input: &RenderInput) -> Result<RenderOutput, RenderError> {
        renderer.render(input)
    }
    let _render = render;
    let kind: DiagramKind = RenderKind::PlantUml;
    assert_eq!(kind, DiagramKind::PlantUml);
    assert_eq!(
        RenderError::UnsupportedKind.to_string(),
        "unsupported diagram kind"
    );
}

#[test]
fn input_round_trips_with_existing_kind_and_serde_field_names() -> Result<(), serde_json::Error> {
    let expected = json!({
        "kind": "PlantUml",
        "source": "@startuml\nAlice -> Bob\n@enduml",
        "config": {"vendor_config": {"plantuml_theme": "cyborg"}},
        "policy": {
            "max_width": 640, "max_height": null, "padding": null,
            "background": null, "cache_profile": null
        },
        "context": {"theme_fingerprint": "legacy", "document_id": null, "theme": null}
    });
    let input: RenderInput = serde_json::from_value(expected.clone())?;
    assert_eq!(input.kind, RenderKind::PlantUml);
    assert_eq!(serde_json::to_value(input)?, expected);
    Ok(())
}
