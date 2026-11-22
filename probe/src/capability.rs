//! Capability page: one visual feature per gpui-ohos render API, one hilog
//! line per feature, so `scripts/build-probe-hap.sh --capability` can produce a
//! three-state table (works / silent / crash) with a screenshot as evidence.
//!
//! Toggle with `c` from the grid page. Everything on this page is drawn with
//! the same primitives `herdr-app` uses for its terminal view; the row label
//! says which API the row exercises.
//!
//! hilog tag: `herdr-probe`.

extern crate gpui_ohos as gpui;

use gpui::{
    canvas, div, img, prelude::*, px, rgb, rgba, svg, AnyElement, BoxShadow, Context, Hsla,
    ImageSource, InteractiveElement, IntoElement, Pixels, Point, SharedString,
    StatefulInteractiveElement,
};
use std::sync::Arc;

use crate::{ProbeView, TAG};

/// 16x16 checkerboard rendered as an image: the `paint_image` probe.
const SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 16 16">
  <rect width="16" height="16" fill="#0b0b0f"/>
  <circle cx="8" cy="8" r="7" fill="#2aa8b8"/>
  <path d="M8 2 L14 13 L2 13 Z" fill="#f0d060"/>
</svg>"##;

impl ProbeView {
    /// Log one line per feature, once per page paint.
    fn cap_log(&self, line: &str) {
        if self.cap_painted.get() {
            return;
        }
        log::info!("{TAG} capability {line}");
    }

    /// Announce the capability rows. Called from the `c` hotkey rather than from
    /// `capability_page`: log records emitted inside the paint path are not
    /// flushed to hilog reliably, while an event-handler record always lands.
    pub(crate) fn log_rows(&mut self) {
        for line in [
            "01 quad-fill",
            "02 quad-rounded-border",
            "03 shadow",
            "04 text-mono",
            "05 image (paint_image)",
            "06 svg (rasterised image)",
            "07 clip (overflow_hidden)",
            "08 opacity (group 0.35)",
            "09 hit-test (on_click)",
            "10 cursor (cursor_pointer)",
            "11 multi-window (open_window)",
            "12 offscreen (clipped child)",
        ] {
            log::warn!("{TAG} capability {line}");
        }
    }

    fn row(&self, label: &str, demo: impl IntoElement) -> AnyElement {
        div()
            .flex()
            .flex_row()
            .items_center()
            .gap_2()
            .w_full()
            .h(px(64.0))
            .child(div().w(px(300.0)).child(SharedString::from(label.to_string())))
            .child(demo)
            .into_any_element()
    }

    pub(crate) fn capability_page(&mut self, cx: &mut Context<ProbeView>) -> AnyElement {
        let swatch = self.image.clone();
        let clicks = self.cap_clicks;
        let hovers = self.cap_hovers;

        let page = div()
            .id("capability-root")
            .size_full()
            .bg(rgb(0x0b0b0f))
            .text_color(rgb(0xd8d8e0))
            .p(px(12.0))
            .flex()
            .flex_col()
            .gap_1()
            .child(div().h(px(28.0)).child(SharedString::from(
                "CAPABILITY PAGE — press c for the grid, d/r still toggle debug/text mode",
            )))
            // 00 glyph variants: text vs emoji presentation, and an unmapped
            // astral character. Cropped for the TASK-1.7.5 evidence table.
            .child(self.row(
                "00 glyph variants",
                div()
                    .h(px(40.0))
                    .w(px(600.0))
                    .child(SharedString::from(
                        "☀ ☀︎ ☀️ | ⛅ ⛅︎ ⛅️ | 🙂 🙂︎ 🙂️ | 𝄞 𝕏",
                    ))
                    .into_any_element(),
            ))
            // 01 quad fill
            .child(self.row(
                "01 quad fill (paint_quad)",
                div().size(px(48.0)).bg(rgb(0x3b6fd4)).into_any_element(),
            ))
            // 02 rounded corners + border
            .child(self.row(
                "02 quad rounded + border",
                div()
                    .size(px(48.0))
                    .bg(rgb(0x36a64f))
                    .rounded(px(12.0))
                    .border_1()
                    .border_color(rgb(0xf0d060))
                    .into_any_element(),
            ))
            // 03 box shadow
            .child(self.row(
                "03 shadow (BoxShadow)",
                div()
                    .size(px(48.0))
                    .bg(rgb(0xa05ac0))
                    .shadow(vec![BoxShadow {
                        color: Hsla::from(rgb(0xffffff)),
                        offset: Point::new(px(0.0), px(6.0)),
                        blur_radius: px(14.0),
                        spread_radius: px(2.0),
                        inset: false,
                    }])
                    .into_any_element(),
            ))
            // 04 monochrome text
            .child(self.row(
                "04 text (mono sprite)",
                div()
                    .h(px(40.0))
                    .child(SharedString::from("Hermes 中文 A你B 0123456789"))
                    .into_any_element(),
            ))
            // 05 image through the element pipeline (paint_image)
            .child(self.row(
                "05 image (paint_image)",
                img(ImageSource::Render(Arc::clone(&swatch)))
                    .w(px(48.0))
                    .h(px(48.0))
                    .into_any_element(),
            ))
            // 06 svg (rasterised, then painted as an image)
            .child(self.row(
                "06 svg (rasterised image)",
                svg()
                    .data(SVG)
                    .w(px(48.0))
                    .h(px(48.0))
                    .text_color(rgb(0xff00ff))
                    .into_any_element(),
            ))
            // 06b svg via window.paint_svg directly (bypasses the Svg element)
            .child(self.row(
                "06b svg (paint_svg direct)",
                canvas(
                    |_, _, _| (),
                    |bounds, _, window, cx| {
                        window
                            .paint_svg(
                                bounds,
                                SharedString::from("__binary_svg__probe"),
                                Some(SVG),
                                Default::default(),
                                rgba(0xff00ff).into(),
                                cx,
                            )
                            .ok();
                    },
                )
                .w(px(48.0))
                .h(px(48.0))
                .into_any_element(),
            ))
            // 07 clip: 200px child inside a 48px clipped box
            .child(self.row(
                "07 clip (overflow_hidden)",
                div()
                    .size(px(48.0))
                    .overflow_hidden()
                    .bg(rgb(0x1c1c22))
                    .child(
                        div()
                            .mt(px(18.0))
                            .ml(px(18.0))
                            .w(px(200.0))
                            .h(px(200.0))
                            .bg(rgb(0xd33f3f)),
                    )
                    .into_any_element(),
            ))
            // 08 group opacity
            .child(self.row(
                "08 opacity (group 0.35)",
                div()
                    .size(px(48.0))
                    .opacity(0.35)
                    .bg(rgb(0x5fd35f))
                    .into_any_element(),
            ))
            // 09 hit test
            .child(self.row(
                "09 hit-test (on_click)",
                div()
                    .id("cap-hit")
                    .size(px(48.0))
                    .bg(rgb(0x2aa8b8))
                    .child(
                        div()
                            .size_full()
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(SharedString::from(format!("{clicks}"))),
                    )
                    .on_click(cx.listener(|this, _, _, _| {
                        this.cap_clicks += 1;
                        log::info!("{TAG} capability 09 hit-test click={}", this.cap_clicks);
                        this.cap_painted.set(false);
                    }))
                    .into_any_element(),
            ))
            // 10 cursor style + hover
            .child(self.row(
                "10 cursor (cursor_pointer)",
                div()
                    .id("cap-cursor")
                    .size(px(48.0))
                    .bg(rgb(0x6f9ef0))
                    .cursor_pointer()
                    .on_hover(cx.listener(|this, hovered: &bool, _, _| {
                        if *hovered {
                            this.cap_hovers += 1;
                            log::info!(
                                "{TAG} capability 10 cursor hover=true count={}",
                                this.cap_hovers
                            );
                        }
                    }))
                    .into_any_element(),
            ))
            // 11 second window
            .child(self.row(
                "11 multi-window (open_window)",
                div()
                    .id("cap-window")
                    .size(px(48.0))
                    .bg(rgb(0xf0d060))
                    .child(
                        div()
                            .size_full()
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(SharedString::from("win")),
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        log::info!("{TAG} capability 11 multi-window request");
                        this.cap_painted.set(false);
                        let opened = cx.open_window(
                            gpui::WindowOptions {
                                window_bounds: Some(gpui::WindowBounds::Windowed(
                                    gpui::Bounds::new(
                                        gpui::point(px(420.0), px(320.0)),
                                        gpui::size(px(360.0), px(240.0)),
                                    ),
                                )),
                                ..Default::default()
                            },
                            |_window, cx| {
                                let view = cx.new(|cx| ProbeView::new(cx));
                                cx.new(|_| CapabilityChild { inner: view })
                            },
                        );
                        match opened {
                            Ok(_) => log::info!("{TAG} capability 11 multi-window opened ok"),
                            Err(err) => {
                                log::error!("{TAG} capability 11 multi-window error={err:?}")
                            }
                        }
                    }))
                    .into_any_element(),
            ))
            // 12 offscreen: content pushed outside the clipped parent
            .child(self.row(
                "12 offscreen (clipped child)",
                div()
                    .size(px(48.0))
                    .overflow_hidden()
                    .bg(rgb(0x1c1c22))
                    .child(div().mt(px(56.0)).w(px(48.0)).h(px(48.0)).bg(rgb(0xf05f5f)))
                    .into_any_element(),
            ));

        self.cap_painted.set(true);
        let _: Pixels = px(0.0);
        page.into_any_element()
    }
}

/// Placeholder entity used as the second window's root so the multi-window row
/// has something real to open; it renders the probe grid inside.
struct CapabilityChild {
    inner: gpui::Entity<ProbeView>,
}

impl gpui::Render for CapabilityChild {
    fn render(&mut self, _window: &mut gpui::Window, cx: &mut gpui::Context<Self>) -> impl IntoElement {
        div().size_full().child(self.inner.clone())
    }
}
