//! Unit tests for scene-aware portrait outfit resolution, new emotion suffixes,
//! ambient tints, ending cover mapping, and atlas-prefix preservation.
use crate::art;

#[test]
fn expr_suffix_covers_all_five_emotions() {
    assert_eq!(art::expr_suffix(0), "neutral");
    assert_eq!(art::expr_suffix(1), "intense");
    assert_eq!(art::expr_suffix(2), "troubled");
    assert_eq!(art::expr_suffix(3), "nervous");
    assert_eq!(art::expr_suffix(4), "happy");
    assert_eq!(art::expr_suffix(99), "neutral");
}

#[test]
fn resolve_portrait_uses_scene_outfit_for_neutral_and_preserves_emotions() {
    // Staged rain outfit variants
    for char_name in ["yusuf", "kamal", "mansour", "rustum", "salem"] {
        assert_eq!(
            art::resolve_portrait_frame(char_name, "bg_station_rain", 0),
            format!("{char_name}_rain_neutral")
        );
        // Non-neutral emotions must never be masked by a neutral-only outfit variant.
        assert_eq!(
            art::resolve_portrait_frame(char_name, "bg_station_rain", 3),
            format!("{char_name}_nervous")
        );
        assert_eq!(
            art::resolve_portrait_frame(char_name, "bg_station_rain", 4),
            format!("{char_name}_happy")
        );
    }

    // Staged night outfit variants
    assert_eq!(
        art::resolve_portrait_frame("yusuf", "bg_canal_night", 0),
        "yusuf_night_neutral"
    );
    assert_eq!(
        art::resolve_portrait_frame("hassan", "bg_canal_night", 0),
        "hassan_night_neutral"
    );
    assert_eq!(
        art::resolve_portrait_frame("hassan", "bg_canal_night", 2),
        "hassan_troubled"
    );

    // Staged fire outfit variant
    assert_eq!(
        art::resolve_portrait_frame("yusuf", "bg_fire_archive", 0),
        "yusuf_fire_neutral"
    );
    assert_eq!(
        art::resolve_portrait_frame("yusuf", "bg_fire_archive", 1),
        "yusuf_intense"
    );

    // Characters without an outfit variant fall back cleanly to default.
    assert_eq!(
        art::resolve_portrait_frame("amina", "bg_station_rain", 0),
        "amina_neutral"
    );
    assert_eq!(
        art::resolve_portrait_frame("tariq", "bg_canal_night", 3),
        "tariq_nervous"
    );
}

#[test]
fn ending_cover_and_atlas_prefix_helpers() {
    assert_eq!(art::ending_cover_frame(1), "ending_01");
    assert_eq!(art::ending_cover_frame(6), "ending_06");
    assert_eq!(art::ending_cover_frame(0), "ending_01");
    assert_eq!(art::ending_cover_frame(99), "ending_06");

    assert_eq!(
        art::atlas_with_prefix(
            "assets/atlases/backgrounds.atlas.json",
            art::ENDINGS_ATLAS_FILE
        ),
        "assets/atlases/endings.atlas.json"
    );
    assert_eq!(
        art::atlas_with_prefix(
            "../assets/atlases/portraits.atlas.json",
            art::ENDINGS_ATLAS_FILE
        ),
        "../assets/atlases/endings.atlas.json"
    );

    assert_ne!(art::scene_portrait_tint("bg_station_rain"), [1.0, 1.0, 1.0]);
    assert_ne!(art::scene_portrait_tint("bg_canal_night"), [1.0, 1.0, 1.0]);
    assert_ne!(art::scene_portrait_tint("bg_fire_archive"), [1.0, 1.0, 1.0]);
    assert_eq!(art::scene_portrait_tint("bg_clinic"), [1.0, 1.0, 1.0]);
}

#[test]
fn ending_modal_cover_box_never_overlaps_divider_title_or_body_text() {
    for m in [&crate::layout::PORTRAIT, &crate::layout::LANDSCAPE] {
        let (cx, cy) = m.modal_portrait_box_center;
        let [bw, bh] = m.modal_portrait_box_size;
        let box_left = cx - bw * 0.5;
        let box_right = cx + bw * 0.5;
        let box_top = cy - bh * 0.5;
        let box_bottom = cy + bh * 0.5;

        // 1. Cover sprite (360x800) fits cleanly inside the framed box.
        let sw = 360.0 * m.modal_portrait_sprite_scale;
        let sh = 800.0 * m.modal_portrait_sprite_scale;
        assert!(sw < bw, "{:?}: sprite w {sw} >= box w {bw}", m.kind);
        assert!(sh < bh, "{:?}: sprite h {sh} >= box h {bh}", m.kind);

        // 2. Right edge of box stays strictly left of RTL title/timestamp text.
        let header_left = m.notebook_text_x - m.modal_portrait_inner_w;
        assert!(
            box_right < header_left,
            "{:?}: box_right {box_right} overlaps header_left {header_left}",
            m.kind
        );

        // 3. Bottom edge of box stays strictly above divider and body lines.
        assert!(
            box_bottom < m.modal_divider_y,
            "{:?}: box_bottom {box_bottom} overlaps divider {}",
            m.kind,
            m.modal_divider_y
        );
        assert!(
            m.modal_divider_y < m.modal_body_y0,
            "{:?}: divider {} not above body_y0 {}",
            m.kind,
            m.modal_divider_y,
            m.modal_body_y0
        );

        // 4. Locked mask rows stay inside the vertical bounds of the box.
        let last_mask_y = m.modal_locked_mask_y0 + 3.0 * m.modal_locked_mask_step;
        assert!(box_left >= 0.0 && m.modal_locked_mask_y0 > box_top);
        assert!(last_mask_y < box_bottom);
    }
}

#[test]
fn landscape_notify_toast_clears_dialogue_card_and_portrait() {
    let m = &crate::layout::LANDSCAPE;
    let max_h = m.notify_card_heights[2];
    let notify_left = m.notify_center_x - m.notify_card_width * 0.5;
    let notify_right = m.notify_center_x + m.notify_card_width * 0.5;
    let notify_bottom = m.notify_card_top + max_h;

    let dialogue_left = m.dialogue_card_center.0 - m.dialogue_card_size[0] * 0.5;
    let portrait_top = m.portrait_base.1 - 128.0 * m.portrait_scale;

    assert!(notify_left >= 0.0);
    assert!(
        notify_right < dialogue_left,
        "notify_right {notify_right} overlaps dialogue_left {dialogue_left}"
    );
    assert!(
        notify_bottom < portrait_top,
        "notify_bottom {notify_bottom} overlaps portrait_top {portrait_top}"
    );
}
