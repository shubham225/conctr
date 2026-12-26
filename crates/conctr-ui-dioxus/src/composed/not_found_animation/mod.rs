use dioxus::prelude::*;

const CSS: Asset = asset!("/src/composed/not_found_animation/style.css");

#[component]
pub fn NotFoundAnimation() -> Element {
    rsx! {
        document::Stylesheet { href: CSS }
        div { class: "main_wrapper", aria_hidden: "true",
            div { class: "main",
                div { class: "antenna",
                    div { class: "antenna_shadow" }
                    div { class: "a1" }
                    div { class: "a1d" }
                    div { class: "a2" }
                    div { class: "a2d" }
                    div { class: "a_base" }
                }
                div { class: "tv",
                    div { class: "cruve",
                        svg {
                            class: "curve_svg",
                            xmlns: "http://www.w3.org/2000/svg",
                            view_box: "0 0 189.929 189.929",
                            path { d: "M70.343,70.343c-30.554,30.553-44.806,72.7-39.102,115.635l-29.738,3.951C-5.442,137.659,11.917,86.34,49.129,49.13C86.34,11.918,137.664-5.445,189.928,1.502l-3.95,29.738C143.041,25.54,100.895,39.789,70.343,70.343z" }
                        }
                    }
                    div { class: "display_div",
                        div { class: "screen_out",
                            div { class: "screen_out1",
                                div { class: "screen",
                                    span { class: "notfound_text", "NOT FOUND" }
                                }
                                div { class: "screenM",
                                    span { class: "notfound_text", "NOT FOUND" }
                                }
                            }
                        }
                    }
                    div { class: "lines",
                        div { class: "line1" }
                        div { class: "line2" }
                        div { class: "line3" }
                    }
                    div { class: "buttons_div",
                        div { class: "b1",
                            div {}
                        }
                        div { class: "b2" }
                        div { class: "speakers",
                            div { class: "g1",
                                div { class: "g11" }
                                div { class: "g12" }
                                div { class: "g13" }
                            }
                            div { class: "g" }
                            div { class: "g" }
                        }
                    }
                }
                div { class: "bottom",
                    div { class: "base1" }
                    div { class: "base2" }
                    div { class: "base3" }
                }
            }
            div { class: "text_404",
                div { class: "text_4041", "4" }
                div { class: "text_4042", "0" }
                div { class: "text_4043", "4" }
            }
        }
    }
}
