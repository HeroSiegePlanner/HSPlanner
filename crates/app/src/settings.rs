//! Application preferences dialog, after the reference SettingsModal.
use crate::chrome::SAVE_SHORTCUT;
use gpui_kit::{base::Link, component::checkbox::Checkbox, prelude::*, *};
use hsplanner_build::session::{Session, Settings};
use hsplanner_ui::components::{ModalSize, PlannerDialogExt};
use hsplanner_ui::{
    components::{modal_eyebrow, modal_header, modal_layout},
    controls::segment,
    i18n::{self, Language, tr, trf},
    numbers::compact,
    theme::{self, TooltipTheme, UI_ZOOM_STEPS},
    tooltip_text::TooltipText,
};

const KOFI_URL: &str = "https://ko-fi.com/zium1337";
const GITHUB_URL: &str = "https://github.com/zium1337/HSPlanner";
const NUMBER_SCALES: [(&str, &str, f64); 4] = [
    ("none", "settings.none", 12_345.),
    ("thousands", "settings.thousands", 12_345.),
    ("millions", "settings.millions", 12_345_678.),
    ("billions", "settings.billions", 12_345_678_901.),
];
const PREVIEW_SAMPLES: [f64; 3] = [45_678., 12_345_678., 2_500_000_000.];

pub(super) fn open(session: Entity<Session>, window: &mut Window, cx: &mut App) {
    let view = cx.new(|cx| SettingsView::new(session, cx));
    window.open_planner_modal(cx, ModalSize::Standard, move |dialog, _, _| {
        dialog.child(view.clone())
    });
}

struct SettingsView {
    session: Entity<Session>,
    _subscriptions: Vec<Subscription>,
}

impl SettingsView {
    fn new(session: Entity<Session>, cx: &mut Context<Self>) -> Self {
        let subscriptions = vec![cx.observe(&session, |_, _, cx| cx.notify())];
        Self {
            session,
            _subscriptions: subscriptions,
        }
    }

    fn edit(&self, cx: &mut Context<Self>, edit: impl FnOnce(&mut Settings)) {
        self.session.update(cx, |session, cx| {
            let mut settings = session.state().settings.clone();
            edit(&mut settings);
            i18n::apply_language(&settings.language, cx);
            session.set_settings(settings);
            cx.notify();
        });
    }
}

fn section(id: &'static str, title: &str, cx: &App) -> Div {
    let p = cx.global::<TooltipTheme>();
    div().flex().flex_col().gap_2().child(
        div()
            .mb_0p5()
            .pb_1p5()
            .flex()
            .items_center()
            .gap_2()
            .border_b_1()
            .border_color(p.accent_deep.opacity(0.2))
            .font_family(theme::MONO_FONT_FAMILY)
            .text_size(rems(10. / 13.))
            .text_color(p.accent_hot.opacity(0.7))
            .child(div().size_1().flex_none().rounded_full().bg(p.accent_deep))
            .child(TooltipText::new(id, title.to_uppercase(), 0.18)),
    )
}

fn hint(text: String, color: Hsla) -> Div {
    div()
        .font_family(theme::MONO_FONT_FAMILY)
        .text_size(rems(10. / 13.))
        .text_color(color)
        .child(text)
}

fn description(text: &'static str, cx: &App) -> Div {
    div()
        .pl_6()
        .text_size(rems(12. / 13.))
        .text_color(cx.global::<TooltipTheme>().muted)
        .child(text)
}

fn external(id: &'static str, label: &'static str, url: &'static str, cx: &App) -> Link {
    Link::new(id)
        .child(label)
        .href(url)
        .text_color(cx.global::<TooltipTheme>().accent_hot)
        .underline()
        .accessibility_label(label)
        .open_with(|url, _, _, cx| cx.open_url(url))
}

impl Render for SettingsView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = cx.global::<TooltipTheme>();
        let settings = self.session.read(cx).state().settings.clone();
        let language = section("settings-language", tr("settings.language"), cx)
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap_1p5()
                    .children(Language::ALL.into_iter().map(|language| {
                        segment(
                            SharedString::from(format!("settings-language-{}", language.code())),
                            language.name(),
                            Language::from_code(&settings.language) == language,
                            cx,
                        )
                        .accessibility_label(language.name())
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.edit(cx, |settings| settings.language = language.code().into());
                        }))
                    })),
            )
            .child(hint(tr("settings.language_hint").into(), p.faint));
        let zoom = theme::normalize_zoom(settings.ui_zoom);
        let scale = settings.number_scale.clone();
        let preview = PREVIEW_SAMPLES
            .iter()
            .map(|sample| compact(*sample, &scale))
            .collect::<Vec<_>>()
            .join("  ·  ");
        let saving = section("settings-saving", tr("settings.saving"), cx)
            .child(
                Checkbox::new("settings-auto-save")
                    .label(tr("settings.auto_save"))
                    .checked(settings.auto_save)
                    .on_click(cx.listener(|this, checked: &bool, _, cx| {
                        let checked = *checked;
                        this.edit(cx, |settings| settings.auto_save = checked);
                    })),
            )
            .child(description(tr("settings.auto_save_hint"), cx))
            .child(if settings.auto_save {
                hint(
                    trf(
                        "settings.instant_save",
                        &[("shortcut", SAVE_SHORTCUT.into())],
                    ),
                    p.faint,
                )
            } else {
                hint(
                    trf(
                        "settings.manual_save",
                        &[("shortcut", SAVE_SHORTCUT.into())],
                    ),
                    p.accent_hot.opacity(0.8),
                )
            });
        let numbers = section("settings-numbers", tr("settings.numbers"), cx)
            .child(
                div()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(tr("settings.largest_unit")),
            )
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap_1p5()
                    .children(NUMBER_SCALES.into_iter().map(|(key, label, sample)| {
                        segment(
                            SharedString::from(format!("settings-scale-{key}")),
                            format!("{} · {}", tr(label), compact(sample, key)),
                            scale == key,
                            cx,
                        )
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.edit(cx, |settings| settings.number_scale = key.into());
                        }))
                    })),
            )
            .child(
                div()
                    .flex()
                    .gap_1p5()
                    .child(hint(tr("settings.preview").into(), p.faint))
                    .child(hint(preview, p.accent_hot.opacity(0.8))),
            );
        let display = section("settings-display", tr("settings.display"), cx)
            .child(
                div()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(tr("settings.ui_scale")),
            )
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap_1p5()
                    .children(UI_ZOOM_STEPS.into_iter().map(|step| {
                        segment(
                            SharedString::from(format!("settings-zoom-{}", (step * 100.) as u32)),
                            format!("{:.0}%", step * 100.),
                            (zoom - step).abs() < 0.001,
                            cx,
                        )
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.edit(cx, |settings| settings.ui_zoom = step);
                        }))
                    })),
            );
        let updates = section("settings-updates", tr("settings.updates"), cx)
            .child(
                Checkbox::new("settings-beta")
                    .label(tr("settings.beta"))
                    .checked(settings.beta_updates)
                    .on_click(cx.listener(|this, checked: &bool, _, cx| {
                        let checked = *checked;
                        this.edit(cx, |settings| settings.beta_updates = checked);
                    })),
            )
            .child(description(tr("settings.beta_hint"), cx))
            .child(hint(tr("settings.beta_warning").into(), p.negative));
        let credits = section("settings-credits", tr("settings.credits"), cx)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2p5()
                    .child(img(crate::chrome::logo()).size(rems(20. / 13.)))
                    .child(
                        div()
                            .font_family(theme::MONO_FONT_FAMILY)
                            .text_size(rems(12. / 13.))
                            .text_color(p.accent_hot)
                            .child(TooltipText::new("settings-brand", "HSPLANNER", 0.18)),
                    )
                    .child(
                        div()
                            .rounded_sm()
                            .border_1()
                            .border_color(p.border_strong)
                            .px_1p5()
                            .font_family(theme::MONO_FONT_FAMILY)
                            .text_size(rems(10. / 13.))
                            .text_color(p.muted)
                            .child(format!("v{}", env!("CARGO_PKG_VERSION"))),
                    ),
            )
            .child(
                div()
                    .text_size(rems(12. / 13.))
                    .text_color(p.muted)
                    .child(tr("settings.author")),
            )
            .child(
                div()
                    .flex()
                    .gap_3()
                    .child(external(
                        "settings-kofi",
                        tr("settings.support"),
                        KOFI_URL,
                        cx,
                    ))
                    .child(external("settings-github", "GitHub", GITHUB_URL, cx)),
            )
            .child(
                div()
                    .mt_1()
                    .pt_2p5()
                    .border_t_1()
                    .border_color(p.border)
                    .child(hint(tr("settings.disclaimer").to_uppercase(), p.faint)),
            );
        modal_layout(window)
            .text_size(rems(1.))
            .child(modal_header(
                modal_eyebrow("settings-eyebrow", tr("settings.preferences")),
                tr("settings.title"),
                Some(tr("settings.local").into()),
                cx,
            ))
            .child(
                div()
                    .id("settings-body")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .px_6()
                    .py_5()
                    .flex()
                    .flex_col()
                    .gap_6()
                    .child(language)
                    .child(saving)
                    .child(numbers)
                    .child(display)
                    .child(updates)
                    .child(credits),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::{NUMBER_SCALES, compact};

    #[test]
    fn each_number_scale_shows_what_it_does_to_a_number() {
        let samples = NUMBER_SCALES.map(|(key, _, sample)| compact(sample, key));
        assert_eq!(samples, ["12,345", "12.3k", "12.3M", "12.3B"]);
    }
}
