use crate::session::Session;
use gpui::{
    App, Bounds, ClipboardItem, Context, FocusHandle, FontWeight, KeyDownEvent, ScrollStrategy,
    UniformListScrollHandle, Window, WindowBounds, WindowOptions, div, prelude::*, px, rgb, size,
    uniform_list,
};

const INK: u32 = 0x17302c;
const DIM: u32 = 0x536c68;
const BORDER: u32 = 0xd7e1dd;
const GREEN: u32 = 0x006d58;
const MINT: u32 = 0xd4f3e7;

pub fn open(session: Session) -> Result<(), String> {
    if cfg!(target_os = "linux") && std::env::var_os("DISPLAY").is_none() {
        return Err("An X11 display is required. Try --inspect FILE for headless use.".into());
    }
    gpui_platform::application()
        .with_quit_mode(gpui::QuitMode::LastWindowClosed)
        .run(move |cx: &mut App| {
            let bounds = Bounds::centered(None, size(px(1000.), px(640.)), cx);
            let opts = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            };
            let opening = cx.open_window(opts, move |window, cx| {
                window.set_window_title("OpenDocs GPUI Probe");
                cx.new(|cx: &mut Context<Editor>| {
                    let focus = cx.focus_handle();
                    window.focus(&focus, cx);
                    let editor = cx.weak_entity();
                    window.on_window_should_close(cx, move |_, cx| {
                        editor
                            .update(cx, |this, cx| this.can_quit(cx))
                            .unwrap_or(true)
                    });
                    Editor {
                        session,
                        focus,
                        scroll: UniformListScrollHandle::new(),
                        replace: false,
                        status: String::new(),
                    }
                })
            });
            cx.spawn(async move |cx| {
                if let Err(e) = opening.await {
                    eprintln!("Cannot open window · {e:#}");
                    std::process::exit(1);
                }
                cx.update(|cx| cx.activate(true));
            })
            .detach();
        });
    Ok(())
}

struct Editor {
    session: Session,
    focus: FocusHandle,
    scroll: UniformListScrollHandle,
    replace: bool,
    status: String,
}

impl Editor {
    fn can_quit(&mut self, cx: &mut Context<Self>) -> bool {
        if self.session.dirty() {
            self.status = "Save with Ctrl+S or discard with Esc before closing".into();
            cx.notify();
            return false;
        }
        true
    }

    fn select(&mut self, index: usize, cx: &mut Context<Self>) {
        self.status = self.session.select(index).err().unwrap_or_default();
        self.replace = false;
        self.scroll
            .scroll_to_item(self.session.selected, ScrollStrategy::Nearest);
        cx.notify();
    }

    fn save(&mut self, cx: &mut Context<Self>) {
        self.status = match self.session.save() {
            Ok(()) => "Saved to disk".into(),
            Err(e) => e,
        };
        self.replace = false;
        self.scroll
            .scroll_to_item(self.session.selected, ScrollStrategy::Nearest);
        cx.notify();
    }

    fn discard(&mut self, cx: &mut Context<Self>) {
        self.session.draft = self.session.current().text.clone();
        self.replace = false;
        self.status.clear();
        cx.notify();
    }

    fn append(&mut self, text: &str) {
        if self.replace {
            self.session.draft.clear();
            self.replace = false;
        }
        self.session.draft.push_str(text);
    }

    // Intentionally limited to whole-value replacement and appending. A full
    // editor needs EntityInputHandler for IME, selection and cursor geometry.
    fn key(&mut self, event: &KeyDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        let key = &event.keystroke;
        let i = self.session.selected;
        let last = self.session.items.len() - 1;
        if key.modifiers.alt || key.modifiers.platform {
            return;
        }
        self.status.clear();
        match (key.modifiers.control, key.key.as_str()) {
            (true, "a") => self.replace = true,
            (true, "c") => {
                cx.write_to_clipboard(ClipboardItem::new_string(self.session.draft.clone()))
            }
            (true, "v") => {
                if let Some(text) = cx.read_from_clipboard().and_then(|c| c.text()) {
                    self.append(&text);
                }
            }
            (true, "s") => return self.save(cx),
            (true, "q") if self.can_quit(cx) => cx.quit(),
            (true, "home") => return self.select(0, cx),
            (true, "end") => return self.select(last, cx),
            (false, "up") => return self.select(i.saturating_sub(1), cx),
            (false, "down") => return self.select((i + 1).min(last), cx),
            (false, "escape") => return self.discard(cx),
            (false, "backspace") if self.replace => self.append(""),
            (false, "backspace") => {
                self.session.draft.pop();
            }
            (false, "enter") => self.append("\n"),
            (false, _) => {
                if let Some(text) = &key.key_char {
                    self.append(text);
                }
            }
            _ => return,
        }
        cx.notify();
    }

    fn outline(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let count = self.session.items.len();
        let unit = if self.session.kind == "sheet" {
            "CELLS"
        } else {
            "PLAIN BLOCKS"
        };
        div()
            .w(px(314.))
            .h_full()
            .flex_shrink_0()
            .flex()
            .flex_col()
            .bg(rgb(0xf5f8f7))
            .border_r_1()
            .border_color(rgb(BORDER))
            .child(div().p_4().text_xs().text_color(rgb(DIM)).child(format!(
                "{unit}     {} / {count}",
                self.session.selected + 1
            )))
            .child(
                uniform_list(
                    "outline",
                    count,
                    cx.processor(|this, range: std::ops::Range<usize>, _, cx| {
                        range
                            .map(|index| {
                                let entry = &this.session.items[index];
                                let active = this.session.selected == index;
                                let text = entry.value.as_ref().unwrap_or(&entry.text);
                                let first = text
                                    .lines()
                                    .next()
                                    .filter(|line| !line.is_empty())
                                    .unwrap_or("Empty");
                                div()
                                    .id(index)
                                    .h(px(68.))
                                    .px_4()
                                    .py_2()
                                    .cursor_pointer()
                                    .border_l_2()
                                    .border_color(rgb(if active { GREEN } else { 0xf5f8f7 }))
                                    .when(active, |el| el.bg(rgb(MINT)))
                                    .when(!active, |el| el.hover(|el| el.bg(rgb(0xe6efeb))))
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(rgb(DIM))
                                            .truncate()
                                            .child(format!("{}    #{}", entry.label, entry.id)),
                                    )
                                    .child(div().text_sm().truncate().child(first.to_owned()))
                                    .on_click(
                                        cx.listener(move |this, _, _, cx| this.select(index, cx)),
                                    )
                            })
                            .collect()
                    }),
                )
                .track_scroll(&self.scroll)
                .flex_1(),
            )
    }

    fn detail(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let item = self.session.current();
        let indicator = if self.replace {
            "All selected"
        } else if self.session.dirty() {
            "Unsaved"
        } else {
            "On disk"
        };
        div()
            .flex_1()
            .h_full()
            .min_w_0()
            .flex()
            .flex_col()
            .p_6()
            .gap_4()
            .child(
                div()
                    .flex()
                    .justify_between()
                    .text_sm()
                    .text_color(rgb(GREEN))
                    .child(format!("{}     #{}", item.label, item.id))
                    .child(indicator),
            )
            .child(
                div()
                    .id("draft")
                    .flex_1()
                    .p_4()
                    .text_xl()
                    .overflow_y_scroll()
                    .border_1()
                    .border_color(rgb(if self.session.dirty() { GREEN } else { BORDER }))
                    .rounded_md()
                    .when(self.replace, |el| el.bg(rgb(MINT)))
                    .child(self.session.draft.clone()),
            )
            .when_some(item.value.clone(), |el, value| {
                el.child(
                    div()
                        .text_sm()
                        .truncate()
                        .child(format!("Saved value      {value}")),
                )
            })
            .child(
                div()
                    .text_sm()
                    .text_color(rgb(DIM))
                    .child("Type to append   ·   Ctrl+A to replace   ·   Ctrl+V to paste"),
            )
            .child(
                div()
                    .flex()
                    .gap_3()
                    .text_sm()
                    .child(
                        div()
                            .id("save")
                            .rounded_md()
                            .px_4()
                            .py_2()
                            .cursor_pointer()
                            .bg(rgb(GREEN))
                            .text_color(rgb(0xffffff))
                            .hover(|el| el.bg(rgb(INK)))
                            .child("Save   Ctrl+S")
                            .on_click(cx.listener(|this, _, _, cx| this.save(cx))),
                    )
                    .child(
                        div()
                            .id("discard")
                            .rounded_md()
                            .px_4()
                            .py_2()
                            .cursor_pointer()
                            .bg(rgb(0xeff3f1))
                            .hover(|el| el.bg(rgb(BORDER)))
                            .child("Discard   Esc")
                            .on_click(cx.listener(|this, _, _, cx| this.discard(cx))),
                    ),
            )
    }
}

impl Render for Editor {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().size_full().flex().flex_col().text_color(rgb(INK)).bg(rgb(0xffffff))
            .track_focus(&self.focus).on_key_down(cx.listener(Self::key))
            .child(div().flex().items_center().gap_6().px_5().py_4().bg(rgb(INK)).text_color(rgb(0xffffff))
                .child(div().font_weight(FontWeight::BOLD).child("OpenDocs"))
                .child(div().text_sm().truncate().flex_1().child(self.session.title.clone()))
                .child(div().text_xs().text_color(rgb(MINT)).child(format!("{}    /    GPUI PROBE",self.session.kind.to_uppercase()))))
            .child(div().flex().flex_1().min_h_0().child(self.outline(cx)).child(self.detail(cx)))
            .child(div().px_5().py_3().border_t_1().border_color(rgb(BORDER)).text_sm()
                .child(if self.status.is_empty() { "Up / Down to navigate    ·    Ctrl+Home / End to jump    ·    Ctrl+Q to quit".to_owned() } else { self.status.clone() }))
    }
}
