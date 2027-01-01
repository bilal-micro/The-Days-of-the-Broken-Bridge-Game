//! Shared geometry and typography metrics for portrait (1080×2400) and
//! widescreen landscape (1920×1080) two-column RTL layouts.
#![allow(dead_code)]
use mp_runtime::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LayoutKind {
    Portrait,
    Landscape,
}

#[derive(Clone, Copy, Debug)]
pub struct ScaledGap {
    pub base: f32,
    pub scale: f32,
}

impl ScaledGap {
    pub const fn new(base: f32, scale: f32) -> Self {
        Self { base, scale }
    }

    pub fn at(&self, s: f32) -> f32 {
        self.base + self.scale * s
    }
}

pub struct LayoutMetrics {
    pub kind: LayoutKind,
    pub canvas_w: f32,
    pub canvas_h: f32,

    // Left visual stage / background
    pub bg_base: (f32, f32),
    pub bg_scale: f32,
    pub portrait_base: (f32, f32),
    pub portrait_scale: f32,
    pub mood_scrim_center: (f32, f32),
    pub mood_scrim_size: [f32; 2],
    pub mood_scrim_border_w: f32,

    // Right-column backing mask (reuses ENTITY_JOURNAL_BG; zero extra entities)
    pub panel_mask_center: (f32, f32),
    pub panel_mask_size: [f32; 2],
    pub panel_mask_z: f32,

    // Full-screen modal backing (same ENTITY_JOURNAL_BG when a modal is open)
    pub modal_outer_center: (f32, f32),
    pub modal_outer_size: [f32; 2],
    pub modal_outer_z: f32,
    pub modal_outer_alpha: f32,

    // Notebook frame (journal / dossier / about / settings / endings)
    pub frame_center: (f32, f32),
    pub frame_size: [f32; 2],
    pub frame_inner_size: [f32; 2],

    // Gameplay chrome + dialogue card
    pub top_bar_bottom_y: f32,
    pub dialogue_card_center: (f32, f32),
    pub dialogue_card_size: [f32; 2],
    pub dialogue_card_inner_size: [f32; 2],
    pub dialogue_text_x: f32,
    pub dialogue_max_width: f32,
    pub dialogue_speaker_base_size: f32,
    pub dialogue_hint_base_size: f32,
    pub dialogue_line_base_has_portrait: f32,
    pub dialogue_line_base_no_portrait: f32,
    pub dialogue_speaker_y_default: f32,
    pub dialogue_speaker_y_large: f32,
    pub dialogue_accent_x_offset: f32,
    pub dialogue_accent_y_offset: f32,
    pub dialogue_show_y0_has_portrait: f32,
    pub dialogue_show_y0_no_portrait: f32,
    pub dialogue_show_step_has_portrait: f32,
    pub dialogue_show_step_no_portrait: f32,
    pub dialogue_font_base_y0_has_portrait: f32,
    pub dialogue_font_base_y0_no_portrait: f32,
    pub dialogue_font_base_step_has_portrait: f32,
    pub dialogue_font_base_step_no_portrait: f32,
    pub dialogue_nav_top_y: f32,
    pub dialogue_nav_bottom_y: f32,

    // Crisis timer bar
    pub timer_track_x: f32,
    pub timer_track_y: f32,
    pub timer_track_w: f32,
    pub timer_fill_h: f32,

    // Notification toast
    pub notify_card_top: f32,
    pub notify_center_x: f32,
    pub notify_card_width: f32,
    pub notify_accent_x: f32,
    pub notify_text_x: f32,
    pub notify_max_width: f32,
    pub notify_line1_base_size: f32,
    pub notify_line2_base_size: f32,
    pub notify_line_step: ScaledGap,
    pub notify_card_heights: [f32; 3],

    // Notebook / modal text layout
    pub notebook_text_x: f32,
    pub notebook_max_width: f32,
    pub axis_state_x: f32,
    pub axis_bar_center_x: f32,
    pub axis_bar_width: f32,
    pub axis_bar_half_w: f32,
    pub axis_track_size: [f32; 2],
    pub axis_fill_h: f32,
    pub axis_tick_size: [f32; 2],
    pub modal_body_bottom_y: f32,

    pub modal_body_base_size: f32,
    pub modal_title_base_size: f32,
    pub modal_ts_base_size: f32,
    pub modal_portrait_inner_w: f32,
    pub journal_body_base_size: f32,
    pub dossier_body_base_size: f32,
    pub ending_body_base_size: f32,
    pub glossary_body_base_size: f32,
    pub about_body_base_size: f32,
    pub notebook_hdr_base_size: f32,
    pub axis_hdr_base_size: f32,
    pub axis_state_base_size: f32,
    pub axis_explain_base_size: f32,

    pub journal_start_y: f32,
    pub journal_empty_y: f32,
    pub journal_hdr_gap: ScaledGap,
    pub journal_body_gap: ScaledGap,
    pub journal_div_pad: f32,
    pub journal_after_div: f32,

    pub dossier_y0: f32,
    pub dossier_landscape_per_page: usize,
    pub dossier_hdr_gap_3: f32,
    pub dossier_body_gap_3: f32,
    pub dossier_div_pad_3: f32,
    pub dossier_after_div_3: f32,
    pub dossier_hdr_gap_4: f32,
    pub dossier_body_gap_4: f32,
    pub dossier_div_pad_4: f32,
    pub dossier_after_div_4: f32,

    pub motive_y0: f32,
    pub motive_hdr_gap: ScaledGap,
    pub motive_body_gap: ScaledGap,

    pub ending_motive_y0: f32,
    pub ending_line_step: ScaledGap,
    pub ending_para_gap: ScaledGap,
    pub ending_hdr_gap: ScaledGap,
    pub ending_summary_y0: f32,
    pub ending_summary_div1_y: f32,
    pub ending_summary_progress_y: f32,

    pub ending_analysis_block_y0: f32,
    pub ending_analysis_block_step: f32,
    pub ending_analysis_hdr_y_offset: f32,
    pub ending_analysis_state_y_offset: f32,
    pub ending_analysis_bar_y_offset: f32,
    pub ending_analysis_explain_y_offset: f32,
    pub ending_analysis_line_step_small: f32,
    pub ending_analysis_line_step_large: f32,
    pub ending_analysis_div_offset: f32,

    pub ending_glossary_block_y0: f32,
    pub ending_glossary_block_step: f32,
    pub ending_glossary_line_step: ScaledGap,
    pub ending_glossary_hdr_gap: ScaledGap,
    pub ending_glossary_div_offset: f32,

    pub about_y0: f32,
    pub about_line_step: ScaledGap,
    pub about_para_gap: ScaledGap,
    pub about_div_offset: f32,
    pub about_after_div: f32,

    pub modal_title_y0: f32,
    pub modal_title_step_base: f32,
    pub modal_ts_y0_single: f32,
    pub modal_ts_y0_double: f32,
    pub modal_ts_step_base: f32,
    pub modal_divider_y: f32,
    pub modal_body_y0: f32,
    pub modal_line_step: ScaledGap,
    pub modal_visible_rows: usize,
    pub modal_portrait_box_center: (f32, f32),
    pub modal_portrait_box_size: [f32; 2],
    pub modal_portrait_sprite_center: (f32, f32),
    pub modal_portrait_sprite_scale: f32,
    pub modal_locked_mask_center_x: f32,
    pub modal_locked_mask_y0: f32,
    pub modal_locked_mask_step: f32,
    pub modal_locked_mask_size: f32,
}

pub static PORTRAIT: LayoutMetrics = LayoutMetrics {
    kind: LayoutKind::Portrait,
    canvas_w: 1080.0,
    canvas_h: 2400.0,
    bg_base: (540.0, 1200.0),
    bg_scale: 3.0,
    portrait_base: (540.0, 735.0),
    portrait_scale: 2.25,
    mood_scrim_center: (540.0, 1200.0),
    mood_scrim_size: [1080.0, 2400.0],
    mood_scrim_border_w: 220.0,
    panel_mask_center: (540.0, 1200.0),
    panel_mask_size: [1080.0, 2400.0],
    panel_mask_z: 14.0,
    modal_outer_center: (540.0, 1200.0),
    modal_outer_size: [1080.0, 2400.0],
    modal_outer_z: 14.0,
    modal_outer_alpha: 0.97,
    frame_center: (540.0, 1110.0),
    frame_size: [984.0, 1764.0],
    frame_inner_size: [960.0, 1740.0],
    top_bar_bottom_y: 180.0,
    dialogue_card_center: (540.0, 1326.0),
    dialogue_card_size: [1000.0, 552.0],
    dialogue_card_inner_size: [976.0, 528.0],
    dialogue_text_x: 992.0,
    dialogue_max_width: 896.0,
    dialogue_speaker_base_size: 38.0,
    dialogue_hint_base_size: 28.0,
    dialogue_line_base_has_portrait: 46.0,
    dialogue_line_base_no_portrait: 48.0,
    dialogue_speaker_y_default: 1108.0,
    dialogue_speaker_y_large: 1112.0,
    dialogue_accent_x_offset: 70.0,
    dialogue_accent_y_offset: 20.0,
    dialogue_show_y0_has_portrait: 1166.0,
    dialogue_show_y0_no_portrait: 1164.0,
    dialogue_show_step_has_portrait: 60.0,
    dialogue_show_step_no_portrait: 62.0,
    dialogue_font_base_y0_has_portrait: 1174.0,
    dialogue_font_base_y0_no_portrait: 1172.0,
    dialogue_font_base_step_has_portrait: 60.0,
    dialogue_font_base_step_no_portrait: 62.0,
    dialogue_nav_top_y: 1486.0,
    dialogue_nav_bottom_y: 1566.0,
    timer_track_x: 540.0,
    timer_track_y: 1686.0,
    timer_track_w: 880.0,
    timer_fill_h: 12.0,
    notify_card_top: 198.0,
    notify_center_x: 540.0,
    notify_card_width: 960.0,
    notify_accent_x: 1004.0,
    notify_text_x: 982.0,
    notify_max_width: 880.0,
    notify_line1_base_size: 32.0,
    notify_line2_base_size: 30.0,
    notify_line_step: ScaledGap::new(42.0, 4.0),
    notify_card_heights: [88.0, 136.0, 186.0],
    notebook_text_x: 980.0,
    notebook_max_width: 880.0,
    axis_state_x: 100.0,
    axis_bar_center_x: 540.0,
    axis_bar_width: 880.0,
    axis_bar_half_w: 440.0,
    axis_track_size: [880.0, 22.0],
    axis_fill_h: 22.0,
    axis_tick_size: [4.0, 38.0],
    modal_body_bottom_y: 1980.0,
    modal_body_base_size: 34.0,
    modal_title_base_size: 36.0,
    modal_ts_base_size: 24.0,
    modal_portrait_inner_w: 640.0,
    journal_body_base_size: 38.0,
    dossier_body_base_size: 36.0,
    ending_body_base_size: 38.0,
    glossary_body_base_size: 34.0,
    about_body_base_size: 34.0,
    notebook_hdr_base_size: 36.0,
    axis_hdr_base_size: 34.0,
    axis_state_base_size: 28.0,
    axis_explain_base_size: 33.0,
    journal_start_y: 296.0,
    journal_empty_y: 330.0,
    journal_hdr_gap: ScaledGap::new(52.0, 14.0),
    journal_body_gap: ScaledGap::new(46.0, 16.0),
    journal_div_pad: 16.0,
    journal_after_div: 52.0,
    dossier_y0: 320.0,
    dossier_landscape_per_page: 0,
    dossier_hdr_gap_3: 72.0,
    dossier_body_gap_3: 66.0,
    dossier_div_pad_3: 34.0,
    dossier_after_div_3: 96.0,
    dossier_hdr_gap_4: 66.0,
    dossier_body_gap_4: 60.0,
    dossier_div_pad_4: 28.0,
    dossier_after_div_4: 84.0,
    motive_y0: 330.0,
    motive_hdr_gap: ScaledGap::new(54.0, 26.0),
    motive_body_gap: ScaledGap::new(48.0, 22.0),
    ending_motive_y0: 314.0,
    ending_line_step: ScaledGap::new(52.0, 22.0),
    ending_para_gap: ScaledGap::new(24.0, 14.0),
    ending_hdr_gap: ScaledGap::new(48.0, 18.0),
    ending_summary_y0: 310.0,
    ending_summary_div1_y: 1796.0,
    ending_summary_progress_y: 1888.0,
    ending_analysis_block_y0: 268.0,
    ending_analysis_block_step: 422.0,
    ending_analysis_hdr_y_offset: 42.0,
    ending_analysis_state_y_offset: 42.0,
    ending_analysis_bar_y_offset: 122.0,
    ending_analysis_explain_y_offset: 196.0,
    ending_analysis_line_step_small: 56.0,
    ending_analysis_line_step_large: 64.0,
    ending_analysis_div_offset: 362.0,
    ending_glossary_block_y0: 320.0,
    ending_glossary_block_step: 424.0,
    ending_glossary_line_step: ScaledGap::new(48.0, 18.0),
    ending_glossary_hdr_gap: ScaledGap::new(50.0, 22.0),
    ending_glossary_div_offset: 292.0,
    about_y0: 332.0,
    about_line_step: ScaledGap::new(56.0, 24.0),
    about_para_gap: ScaledGap::new(42.0, 18.0),
    about_div_offset: 18.0,
    about_after_div: 84.0,
    modal_title_y0: 290.0,
    modal_title_step_base: 48.0,
    modal_ts_y0_single: 368.0,
    modal_ts_y0_double: 408.0,
    modal_ts_step_base: 34.0,
    modal_divider_y: 488.0,
    modal_body_y0: 558.0,
    modal_line_step: ScaledGap::new(88.0, 18.0),
    modal_visible_rows: 12,
    modal_portrait_box_center: (200.0, 360.0),
    modal_portrait_box_size: [200.0, 200.0],
    modal_portrait_sprite_center: (200.0, 360.0),
    modal_portrait_sprite_scale: 0.72,
    modal_locked_mask_center_x: 200.0,
    modal_locked_mask_y0: 296.0,
    modal_locked_mask_step: 42.0,
    modal_locked_mask_size: 32.0,
};

pub static LANDSCAPE: LayoutMetrics = LayoutMetrics {
    kind: LayoutKind::Landscape,
    canvas_w: 1920.0,
    canvas_h: 1080.0,
    bg_base: (460.0, 540.0),
    bg_scale: 2.6,
    portrait_base: (460.0, 560.0),
    portrait_scale: 2.25,
    mood_scrim_center: (460.0, 540.0),
    mood_scrim_size: [920.0, 1080.0],
    mood_scrim_border_w: 180.0,
    panel_mask_center: (1420.0, 540.0),
    panel_mask_size: [1000.0, 1080.0],
    panel_mask_z: 1.5,
    modal_outer_center: (960.0, 540.0),
    modal_outer_size: [1920.0, 1080.0],
    modal_outer_z: 14.0,
    modal_outer_alpha: 0.97,
    frame_center: (960.0, 540.0),
    frame_size: [1560.0, 920.0],
    frame_inner_size: [1536.0, 896.0],
    top_bar_bottom_y: 128.0,
    dialogue_card_center: (1420.0, 342.0),
    dialogue_card_size: [920.0, 404.0],
    dialogue_card_inner_size: [896.0, 380.0],
    dialogue_text_x: 1832.0,
    dialogue_max_width: 824.0,
    dialogue_speaker_base_size: 24.0,
    dialogue_hint_base_size: 20.0,
    dialogue_line_base_has_portrait: 26.0,
    dialogue_line_base_no_portrait: 28.0,
    dialogue_speaker_y_default: 182.0,
    dialogue_speaker_y_large: 182.0,
    dialogue_accent_x_offset: 70.0,
    dialogue_accent_y_offset: 16.0,
    dialogue_show_y0_has_portrait: 230.0,
    dialogue_show_y0_no_portrait: 230.0,
    dialogue_show_step_has_portrait: 40.0,
    dialogue_show_step_no_portrait: 40.0,
    dialogue_font_base_y0_has_portrait: 230.0,
    dialogue_font_base_y0_no_portrait: 230.0,
    dialogue_font_base_step_has_portrait: 40.0,
    dialogue_font_base_step_no_portrait: 40.0,
    dialogue_nav_top_y: 466.0,
    dialogue_nav_bottom_y: 518.0,
    timer_track_x: 1420.0,
    timer_track_y: 618.0,
    timer_track_w: 860.0,
    timer_fill_h: 10.0,
    notify_card_top: 140.0,
    notify_center_x: 1420.0,
    notify_card_width: 860.0,
    notify_accent_x: 1836.0,
    notify_text_x: 1810.0,
    notify_max_width: 780.0,
    notify_line1_base_size: 20.0,
    notify_line2_base_size: 18.0,
    notify_line_step: ScaledGap::new(26.0, 4.0),
    notify_card_heights: [58.0, 90.0, 122.0],
    notebook_text_x: 1660.0,
    notebook_max_width: 1400.0,
    axis_state_x: 260.0,
    axis_bar_center_x: 960.0,
    axis_bar_width: 1380.0,
    axis_bar_half_w: 690.0,
    axis_track_size: [1380.0, 18.0],
    axis_fill_h: 18.0,
    axis_tick_size: [4.0, 30.0],
    modal_body_bottom_y: 836.0,
    modal_body_base_size: 24.0,
    modal_title_base_size: 28.0,
    modal_ts_base_size: 20.0,
    modal_portrait_inner_w: 1120.0,
    journal_body_base_size: 24.0,
    dossier_body_base_size: 24.0,
    ending_body_base_size: 24.0,
    glossary_body_base_size: 22.0,
    about_body_base_size: 22.0,
    notebook_hdr_base_size: 26.0,
    axis_hdr_base_size: 24.0,
    axis_state_base_size: 20.0,
    axis_explain_base_size: 22.0,
    journal_start_y: 172.0,
    journal_empty_y: 210.0,
    journal_hdr_gap: ScaledGap::new(32.0, 4.0),
    journal_body_gap: ScaledGap::new(30.0, 5.0),
    journal_div_pad: 4.0,
    journal_after_div: 18.0,
    dossier_y0: 168.0,
    dossier_landscape_per_page: 3,
    dossier_hdr_gap_3: 40.0,
    dossier_body_gap_3: 38.0,
    dossier_div_pad_3: 6.0,
    dossier_after_div_3: 24.0,
    dossier_hdr_gap_4: 40.0,
    dossier_body_gap_4: 38.0,
    dossier_div_pad_4: 6.0,
    dossier_after_div_4: 24.0,
    motive_y0: 180.0,
    motive_hdr_gap: ScaledGap::new(32.0, 4.0),
    motive_body_gap: ScaledGap::new(30.0, 6.0),
    ending_motive_y0: 208.0,
    ending_line_step: ScaledGap::new(30.0, 6.0),
    ending_para_gap: ScaledGap::new(18.0, 8.0),
    ending_hdr_gap: ScaledGap::new(32.0, 4.0),
    ending_summary_y0: 208.0,
    ending_summary_div1_y: 810.0,
    ending_summary_progress_y: 836.0,
    ending_analysis_block_y0: 204.0,
    ending_analysis_block_step: 156.0,
    ending_analysis_hdr_y_offset: 16.0,
    ending_analysis_state_y_offset: 16.0,
    ending_analysis_bar_y_offset: 44.0,
    ending_analysis_explain_y_offset: 80.0,
    ending_analysis_line_step_small: 32.0,
    ending_analysis_line_step_large: 32.0,
    ending_analysis_div_offset: 154.0,
    ending_glossary_block_y0: 204.0,
    ending_glossary_block_step: 156.0,
    ending_glossary_line_step: ScaledGap::new(28.0, 4.0),
    ending_glossary_hdr_gap: ScaledGap::new(30.0, 4.0),
    ending_glossary_div_offset: 152.0,
    about_y0: 188.0,
    about_line_step: ScaledGap::new(30.0, 8.0),
    about_para_gap: ScaledGap::new(18.0, 8.0),
    about_div_offset: 10.0,
    about_after_div: 32.0,
    modal_title_y0: 190.0,
    modal_title_step_base: 34.0,
    modal_ts_y0_single: 250.0,
    modal_ts_y0_double: 276.0,
    modal_ts_step_base: 26.0,
    modal_divider_y: 300.0,
    modal_body_y0: 340.0,
    modal_line_step: ScaledGap::new(32.0, 8.0),
    modal_visible_rows: 10,
    modal_portrait_box_center: (330.0, 300.0),
    modal_portrait_box_size: [200.0, 200.0],
    modal_portrait_sprite_center: (330.0, 300.0),
    modal_portrait_sprite_scale: 0.72,
    modal_locked_mask_center_x: 330.0,
    modal_locked_mask_y0: 236.0,
    modal_locked_mask_step: 30.0,
    modal_locked_mask_size: 24.0,
};

pub fn for_canvas(width: u32, height: u32) -> &'static LayoutMetrics {
    if width > height {
        &LANDSCAPE
    } else {
        &PORTRAIT
    }
}

pub fn metrics(app: &GameApp) -> &'static LayoutMetrics {
    let (w, h) = app.canvas_size();
    for_canvas(w, h)
}

impl LayoutMetrics {
    pub fn dialogue_line_size(&self, has_portrait: bool, font_scale_pct: u8) -> f32 {
        let s = (font_scale_pct.clamp(85, 130) as f32) / 100.0;
        let base = if has_portrait {
            self.dialogue_line_base_has_portrait
        } else {
            self.dialogue_line_base_no_portrait
        };
        base * s
    }

    pub fn speaker_y(&self, s: f32) -> f32 {
        match self.kind {
            LayoutKind::Portrait => {
                if s > 1.05 {
                    self.dialogue_speaker_y_large
                } else {
                    self.dialogue_speaker_y_default
                }
            }
            LayoutKind::Landscape => self.dialogue_speaker_y_default,
        }
    }

    pub fn dialogue_line_layout(&self, n_lines: usize, s: f32, accent_y: f32) -> (f32, f32) {
        match self.kind {
            LayoutKind::Portrait => {
                if n_lines >= 6 {
                    (accent_y + 42.0, 52.0)
                } else if n_lines == 5 {
                    (accent_y + 48.0, 58.0)
                } else {
                    (accent_y + 54.0, 66.0 * s.clamp(0.88, 1.05))
                }
            }
            LayoutKind::Landscape => {
                if n_lines >= 6 {
                    (accent_y + 30.0, 40.0)
                } else if n_lines == 5 {
                    (accent_y + 32.0, 44.0)
                } else {
                    (accent_y + 34.0, 48.0)
                }
            }
        }
    }

    pub fn dossier_per_page(&self, font_scale_pct: u8) -> usize {
        if self.dossier_landscape_per_page > 0 {
            self.dossier_landscape_per_page
        } else if font_scale_pct >= 115 {
            3
        } else {
            4
        }
    }
}
