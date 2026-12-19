use leptos::prelude::*;
use leptos::web_sys;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DropdownDot {
    Aktif,
    Nonaktif,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DropdownBadge {
    pub text: String,
    pub class: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DropdownOption {
    pub value: String,
    pub label: String,
    pub hint: Option<String>,
    pub disabled: bool,
    pub dot: Option<DropdownDot>,
    pub badge: Option<DropdownBadge>,
}

impl DropdownOption {
    pub fn new(value: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            hint: None,
            disabled: false,
            dot: None,
            badge: None,
        }
    }

    pub fn with_hint(mut self, hint: impl Into<String>) -> Self {
        let h = hint.into();
        if !h.is_empty() {
            self.hint = Some(h);
        }
        self
    }

    pub fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn with_dot(mut self, dot: DropdownDot) -> Self {
        self.dot = Some(dot);
        self
    }

    pub fn with_badge(mut self, text: impl Into<String>, class: impl Into<String>) -> Self {
        let t = text.into();
        if !t.is_empty() {
            self.badge = Some(DropdownBadge {
                text: t,
                class: class.into(),
            });
        }
        self
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct PopoverRect {
    top: f64,
    left: f64,
    width: f64,
    open_up: bool,
}

impl Default for PopoverRect {
    fn default() -> Self {
        Self {
            top: 0.0,
            left: 0.0,
            width: 260.0,
            open_up: false,
        }
    }
}

fn value_eq(a: &str, b: &str, case_insensitive: bool) -> bool {
    if case_insensitive {
        a.eq_ignore_ascii_case(b)
    } else {
        a == b
    }
}

#[component]
pub fn DropdownSelect(
    #[prop(into)] id: String,
    value: Signal<String>,
    options: Signal<Vec<DropdownOption>>,
    on_change: Callback<String>,
    #[prop(into, default = Signal::derive(|| "-- Pilih --".to_string()))] placeholder: Signal<
        String,
    >,
    #[prop(into, default = Signal::derive(|| false))] disabled: Signal<bool>,
    #[prop(default = false)] searchable: bool,
    #[prop(into, default = "Cari pilihan...".to_string())] search_placeholder: String,
    #[prop(default = false)] highlight_active: bool,
    #[prop(into, default = String::new())] inactive_value: String,
    #[prop(default = false)] case_insensitive_match: bool,
) -> impl IntoView {
    let terbuka = RwSignal::new(false);
    let cari = RwSignal::new(String::new());
    let highlighted_idx = RwSignal::new(Option::<usize>::None);
    let popover_rect = RwSignal::new(PopoverRect::default());

    let trigger_ref = NodeRef::<leptos::html::Button>::new();
    let search_ref = NodeRef::<leptos::html::Input>::new();

    let id_for_controls = format!("{id}-listbox");
    let id_for_search = StoredValue::new(format!("{id}-search"));
    let id_for_listbox = StoredValue::new(format!("{id}-listbox"));
    let search_placeholder = StoredValue::new(search_placeholder);

    let filtered_options = Memo::new(move |_| {
        let all = options.get();
        let q = cari.get().trim().to_lowercase();
        if q.is_empty() {
            return all;
        }
        all.into_iter()
            .filter(|o| {
                o.label.to_lowercase().contains(&q)
                    || o.value.to_lowercase().contains(&q)
                    || o.hint
                        .as_deref()
                        .is_some_and(|h| h.to_lowercase().contains(&q))
                    || o.badge
                        .as_ref()
                        .is_some_and(|b| b.text.to_lowercase().contains(&q))
            })
            .collect::<Vec<_>>()
    });

    let show_search = Memo::new(move |_| searchable || options.get().len() >= 7);

    let selected_option = Memo::new(move |_| {
        let cur = value.get();
        options
            .get()
            .into_iter()
            .find(|o| value_eq(&o.value, &cur, case_insensitive_match))
    });

    let is_active_filter = Memo::new(move |_| {
        if !highlight_active {
            return false;
        }
        let cur = value.get();
        !value_eq(&cur, &inactive_value, case_insensitive_match)
    });

    let focus_trigger = move || {
        if let Some(el) = trigger_ref.get_untracked() {
            let _ = el.focus();
        }
    };

    let compute_position = move || {
        let Some(trigger) = trigger_ref.get_untracked() else {
            return;
        };
        let rect = trigger.get_bounding_client_rect();
        let Some(win) = web_sys::window() else {
            return;
        };
        let vw = win
            .inner_width()
            .ok()
            .and_then(|v| v.as_f64())
            .unwrap_or(1280.0);
        let vh = win
            .inner_height()
            .ok()
            .and_then(|v| v.as_f64())
            .unwrap_or(800.0);

        let max_w = (vw - 16.0).max(180.0);
        let desired_w = rect.width().max(240.0).min(max_w);
        let left = rect.left().max(8.0).min((vw - desired_w - 8.0).max(8.0));

        let space_below = vh - rect.bottom() - 8.0;
        let space_above = rect.top() - 8.0;
        let open_up = space_below < 240.0 && space_above > space_below;
        let top = if open_up {
            rect.top() - 6.0
        } else {
            rect.bottom() + 6.0
        };

        popover_rect.set(PopoverRect {
            top,
            left,
            width: desired_w,
            open_up,
        });
    };

    let sync_highlight_default = move || {
        let opts = filtered_options.get_untracked();
        let cur = value.get_untracked();
        let idx = opts
            .iter()
            .position(|o| !o.disabled && value_eq(&o.value, &cur, case_insensitive_match))
            .or_else(|| opts.iter().position(|o| !o.disabled));
        highlighted_idx.set(idx);
    };

    let open_dropdown = move || {
        if disabled.get_untracked() {
            return;
        }
        cari.set(String::new());
        compute_position();
        sync_highlight_default();
        terbuka.set(true);
    };

    let close_dropdown = move |restore_focus: bool| {
        terbuka.set(false);
        cari.set(String::new());
        highlighted_idx.set(None);
        if restore_focus {
            focus_trigger();
        }
    };

    let select_value = move |val: String| {
        on_change.run(val);
        close_dropdown(true);
    };

    Effect::new(move |_| {
        if terbuka.get() && show_search.get() {
            if let Some(el) = search_ref.get() {
                let _ = el.focus();
            }
        }
    });

    let move_highlight = move |step: isize| {
        let opts = filtered_options.get_untracked();
        if opts.is_empty() {
            highlighted_idx.set(None);
            return;
        }
        let len = opts.len() as isize;
        let start = highlighted_idx
            .get_untracked()
            .map(|i| i as isize)
            .unwrap_or(if step > 0 { -1 } else { 0 });

        let mut cursor = start;
        for _ in 0..len {
            cursor = (cursor + step).rem_euclid(len);
            if !opts[cursor as usize].disabled {
                highlighted_idx.set(Some(cursor as usize));
                return;
            }
        }
    };

    let jump_highlight = move |to_end: bool| {
        let opts = filtered_options.get_untracked();
        let found = if to_end {
            opts.iter().rposition(|o| !o.disabled)
        } else {
            opts.iter().position(|o| !o.disabled)
        };
        highlighted_idx.set(found);
    };

    let commit_highlighted = move || {
        let opts = filtered_options.get_untracked();
        if let Some(idx) = highlighted_idx.get_untracked() {
            if let Some(opt) = opts.get(idx) {
                if !opt.disabled {
                    select_value(opt.value.clone());
                }
            }
        }
    };

    let handle_open_keydown = move |ev: web_sys::KeyboardEvent| {
        match ev.key().as_str() {
            "ArrowDown" => {
                ev.prevent_default();
                move_highlight(1);
            }
            "ArrowUp" => {
                ev.prevent_default();
                move_highlight(-1);
            }
            "Home" => {
                ev.prevent_default();
                jump_highlight(false);
            }
            "End" => {
                ev.prevent_default();
                jump_highlight(true);
            }
            "Enter" => {
                ev.prevent_default();
                ev.stop_propagation();
                commit_highlighted();
            }
            "Escape" => {
                ev.prevent_default();
                ev.stop_propagation();
                close_dropdown(true);
            }
            "Tab" => {
                close_dropdown(false);
            }
            _ => {}
        }
    };

    let on_trigger_keydown = move |ev: web_sys::KeyboardEvent| {
        if disabled.get_untracked() {
            return;
        }
        if !terbuka.get_untracked() {
            match ev.key().as_str() {
                "Enter" | " " | "ArrowDown" | "ArrowUp" => {
                    ev.prevent_default();
                    open_dropdown();
                }
                _ => {}
            }
        } else {
            handle_open_keydown(ev);
        }
    };

    let popover_style = move || {
        let r = popover_rect.get();
        if r.open_up {
            format!(
                "left: {:.1}px; top: {:.1}px; width: {:.1}px; transform: translateY(-100%);",
                r.left, r.top, r.width
            )
        } else {
            format!(
                "left: {:.1}px; top: {:.1}px; width: {:.1}px;",
                r.left, r.top, r.width
            )
        }
    };

    view! {
        <div class="dropdown-field">
            <button
                type="button"
                id=id
                node_ref=trigger_ref
                class=move || {
                    let mut cls = String::from("dropdown-trigger");
                    if terbuka.get() {
                        cls.push_str(" open");
                    }
                    if is_active_filter.get() {
                        cls.push_str(" dropdown-trigger--active");
                    }
                    cls
                }
                data-value=move || value.get()
                aria-haspopup="listbox"
                aria-expanded=move || if terbuka.get() { "true" } else { "false" }
                aria-controls=id_for_controls
                disabled=move || disabled.get()
                on:click=move |_| {
                    if terbuka.get_untracked() {
                        close_dropdown(false);
                    } else {
                        open_dropdown();
                    }
                }
                on:keydown=on_trigger_keydown
            >
                <span class="dropdown-trigger-value">
                    {move || match selected_option.get() {
                        Some(opt) => {
                            let dot_cls = opt.dot.map(|d| match d {
                                DropdownDot::Aktif => "dropdown-dot dropdown-dot-aktif",
                                DropdownDot::Nonaktif => "dropdown-dot dropdown-dot-nonaktif",
                            });
                            let lbl = opt.label;
                            let badge = opt.badge;
                            let is_empty_choice = opt.value.is_empty() && !highlight_active;
                            view! {
                                <span class=if is_empty_choice { "dropdown-trigger-placeholder" } else { "dropdown-trigger-text" }>
                                    {dot_cls.map(|c| view! { <span class=c aria-hidden="true"></span> })}
                                    <span class="dropdown-trigger-label">{lbl}</span>
                                    {badge.map(|b| view! {
                                        <span class=format!("dropdown-trigger-badge {}", b.class)>{b.text}</span>
                                    })}
                                </span>
                            }.into_any()
                        }
                        None => {
                            let ph = placeholder.get();
                            view! {
                                <span class="dropdown-trigger-placeholder">{ph}</span>
                            }.into_any()
                        }
                    }}
                </span>
                <svg
                    class=move || if terbuka.get() { "dropdown-chevron open" } else { "dropdown-chevron" }
                    width="16"
                    height="16"
                    viewBox="0 0 20 20"
                    fill="none"
                    aria-hidden="true"
                >
                    <path
                        d="M5 7.5L10 12.5L15 7.5"
                        stroke="currentColor"
                        stroke-width="1.8"
                        stroke-linecap="round"
                        stroke-linejoin="round"
                    />
                </svg>
            </button>

            <Show when=move || terbuka.get() && !disabled.get()>
                <div
                    class="dropdown-backdrop"
                    aria-hidden="true"
                    on:click=move |_| close_dropdown(false)
                ></div>
                <div
                    class=move || {
                        if popover_rect.get().open_up {
                            "dropdown-popover dropdown-popover--up"
                        } else {
                            "dropdown-popover"
                        }
                    }
                    style=popover_style
                    on:keydown=handle_open_keydown
                >
                    <Show when=move || show_search.get()>
                        <div class="dropdown-search-wrap">
                            <div class="dropdown-search-box">
                                <svg
                                    class="dropdown-search-icon"
                                    width="15"
                                    height="15"
                                    viewBox="0 0 20 20"
                                    fill="none"
                                    aria-hidden="true"
                                >
                                    <circle cx="9" cy="9" r="6" stroke="currentColor" stroke-width="1.75" />
                                    <path d="M13.5 13.5L17 17" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" />
                                </svg>
                                <input
                                    id=move || id_for_search.get_value()
                                    node_ref=search_ref
                                    type="search"
                                    class="dropdown-search-input"
                                    placeholder=move || search_placeholder.get_value()
                                    prop:value=move || cari.get()
                                    on:input=move |ev| {
                                        cari.set(event_target_value(&ev));
                                        let opts = filtered_options.get_untracked();
                                        highlighted_idx.set(opts.iter().position(|o| !o.disabled));
                                    }
                                />
                                <Show when=move || !cari.get().is_empty()>
                                    <button
                                        type="button"
                                        class="dropdown-search-clear"
                                        aria-label="Hapus pencarian"
                                        on:click=move |_| {
                                            cari.set(String::new());
                                            sync_highlight_default();
                                            if let Some(el) = search_ref.get_untracked() {
                                                let _ = el.focus();
                                            }
                                        }
                                    >
                                        "×"
                                    </button>
                                </Show>
                            </div>
                            <Show when=move || !cari.get().trim().is_empty()>
                                <div class="dropdown-search-meta mono">
                                    {move || format!(
                                        "{} dari {} pilihan",
                                        filtered_options.get().len(),
                                        options.get().len()
                                    )}
                                </div>
                            </Show>
                        </div>
                    </Show>

                    <div
                        id=move || id_for_listbox.get_value()
                        class="dropdown-listbox"
                        role="listbox"
                    >
                        <Show
                            when=move || !filtered_options.get().is_empty()
                            fallback=|| view! {
                                <div class="dropdown-empty">"Tidak ada pilihan yang cocok."</div>
                            }
                        >
                            <For
                                each=move || filtered_options.get().into_iter().enumerate()
                                key=|(_, opt)| format!(
                                    "{}::{}::{}",
                                    opt.value,
                                    opt.disabled,
                                    opt.badge.as_ref().map(|b| b.text.as_str()).unwrap_or("")
                                )
                                children=move |(idx, opt)| {
                                    let opt_value = opt.value.clone();
                                    let opt_value_sel = opt.value.clone();
                                    let opt_value_click = opt.value.clone();
                                    let opt_disabled = opt.disabled;
                                    let opt_label = opt.label.clone();
                                    let opt_hint = opt.hint.clone();
                                    let opt_badge = opt.badge.clone();
                                    let dot_cls = opt.dot.map(|d| match d {
                                        DropdownDot::Aktif => "dropdown-dot dropdown-dot-aktif",
                                        DropdownDot::Nonaktif => "dropdown-dot dropdown-dot-nonaktif",
                                    });

                                    let is_selected = Memo::new(move |_| {
                                        value_eq(&value.get(), &opt_value_sel, case_insensitive_match)
                                    });
                                    let is_highlighted = Memo::new(move |_| {
                                        highlighted_idx.get() == Some(idx) && !opt_disabled
                                    });

                                    view! {
                                        <button
                                            type="button"
                                            role="option"
                                            class=move || {
                                                let mut c = String::from("dropdown-option");
                                                if is_selected.get() {
                                                    c.push_str(" selected");
                                                }
                                                if is_highlighted.get() {
                                                    c.push_str(" highlighted");
                                                }
                                                c
                                            }
                                            data-value=opt_value
                                            aria-selected=move || if is_selected.get() { "true" } else { "false" }
                                            aria-disabled=if opt_disabled { "true" } else { "false" }
                                            disabled=opt_disabled
                                            on:mouseenter=move |_| {
                                                if !opt_disabled {
                                                    highlighted_idx.set(Some(idx));
                                                }
                                            }
                                            on:click=move |_| {
                                                if !opt_disabled {
                                                    select_value(opt_value_click.clone());
                                                }
                                            }
                                        >
                                            <span class="dropdown-option-main">
                                                {dot_cls.map(|c| view! { <span class=c aria-hidden="true"></span> })}
                                                <span class="dropdown-option-label">{opt_label}</span>
                                                {opt_badge.map(|b| view! {
                                                    <span class=format!("dropdown-option-badge {}", b.class)>{b.text}</span>
                                                })}
                                                {opt_hint.map(|h| view! {
                                                    <span class="dropdown-option-hint">{h}</span>
                                                })}
                                            </span>
                                            <Show when=move || is_selected.get()>
                                                <svg
                                                    class="dropdown-option-check"
                                                    width="16"
                                                    height="16"
                                                    viewBox="0 0 20 20"
                                                    fill="none"
                                                    aria-hidden="true"
                                                >
                                                    <path
                                                        d="M4.5 10.5L8.2 14.2L15.5 6.5"
                                                        stroke="currentColor"
                                                        stroke-width="2"
                                                        stroke-linecap="round"
                                                        stroke-linejoin="round"
                                                    />
                                                </svg>
                                            </Show>
                                        </button>
                                    }
                                }
                            />
                        </Show>
                    </div>
                </div>
            </Show>
        </div>
    }
}
