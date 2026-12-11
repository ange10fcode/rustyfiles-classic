//! Classic search presentation; ranking, sources, activation and input all stay in HyperSearch.
use super::*;

pub(super) fn classic_geometry(work: [f32; 4]) -> [f32; 4] {
    let width = work[2].clamp(1., WIDTH);
    let height = work[3].clamp(1., 560.);
    [work[0], work[1] + work[3] - height, width, height]
}

impl QuickSearch {
    pub(super) fn render_classic_search(&self, root: Div, list: Div, p: &Palette) -> AnyElement {
        root.border_1()
            .border_color(p.border)
            .child(
                h_flex()
                    .h(px(44.))
                    .flex_shrink_0()
                    .px_4()
                    .items_center()
                    .border_b_1()
                    .border_color(p.divider)
                    .child(div().flex_1().text_size(px(18.)).child(t!("Search")))
                    .child(
                        div()
                            .id("classic-search-close")
                            .p_2()
                            .hover(|d| d.bg(p.hover))
                            .child(Icon::new(L::X).size(px(16.)))
                            .on_click(|_, _, cx| cx.defer(close)),
                    ),
            )
            .when(self.index_building, |d| {
                d.child(
                    div()
                        .px_4()
                        .py_2()
                        .text_xs()
                        .text_color(p.text_secondary)
                        .child(t!(
                            "Dosya dizini hazırlanıyor: bazı dosyalar henüz çıkmayabilir"
                        )),
                )
            })
            .when(self.index_off, |d| {
                d.child(
                    div()
                        .px_4()
                        .py_2()
                        .text_xs()
                        .text_color(p.text_secondary)
                        .child(t!("Dosya araması kapalı: Ayarlar'da ad dizinini açın")),
                )
            })
            .child(
                div()
                    .id("classic-search-results")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .track_scroll(&self.scroll)
                    .when(self.items.is_empty(), |d| {
                        d.child(
                            div()
                                .p_4()
                                .text_sm()
                                .text_color(p.text_secondary)
                                .child(t!("Type to search apps, files and the web")),
                        )
                    })
                    .child(list),
            )
            .child(
                h_flex()
                    .h(px(48.))
                    .flex_shrink_0()
                    .px_3()
                    .gap_2()
                    .items_center()
                    .bg(p.card_bg)
                    .border_t_2()
                    .border_color(rgb(0x0078d7))
                    .child(
                        Icon::new(L::Search)
                            .size(px(18.))
                            .text_color(p.text_secondary),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .child(crate::text_menu::input(&self.input).appearance(false)),
                    ),
            )
            .child(
                h_flex()
                    .h(px(26.))
                    .flex_shrink_0()
                    .px_3()
                    .gap_4()
                    .items_center()
                    .text_xs()
                    .text_color(p.text_secondary)
                    .child(t!("Enter: aç"))
                    .child(t!("Ctrl+Enter: klasörde göster"))
                    .child(t!("Esc: kapat")),
            )
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::classic_geometry;

    #[test]
    fn classic_search_stays_in_the_work_area_on_small_and_left_hand_displays() {
        assert_eq!(
            classic_geometry([-1920., 0., 1920., 1040.]),
            [-1920., 480., 680., 560.]
        );
        assert_eq!(
            classic_geometry([40., 30., 320., 240.]),
            [40., 30., 320., 240.]
        );
        assert_eq!(
            classic_geometry([0., 50., 1366., 718.]),
            [0., 208., 680., 560.]
        );
    }
}
