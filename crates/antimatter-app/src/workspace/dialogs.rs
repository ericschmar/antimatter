use super::*;

pub(super) fn new_row(key: &str, label: &str, kind: NewKind, k: &rune_kit::Kit) -> El {
    let row = hbox()
        .key(key)
        .role("button")
        .label(label)
        .w_full()
        .h(28.0)
        .pl(8.0 + 16.0)
        .pr(8.0)
        .gap(6.0)
        .center_y()
        .radius(k.radius.md)
        .focusable(true)
        .child(icon(&icons::PLUS, 16.0).color(k.c.icon_muted).a11y_hidden())
        .child(
            text(label)
                .font(k.ty.small)
                .color(k.c.text_muted)
                .truncate()
                .grow(1.0),
        );
    k.interactive(row)
        .on_press(move |s: &mut State| s.open_new(kind))
}

pub(super) fn gif_picker(s: &State, layer: &mut Vec<El>, k: &rune_kit::Kit) {
    if !s.gif_picker {
        return;
    }
    let c = &k.c;
    let mut grid = rune::row().gap(4.0).flex_wrap();
    for (i, gif) in s.gif_results.iter().flatten().enumerate() {
        let target = gif.clone();
        let thumb = match s.gifs.get(gif.preview.as_str()) {
            Some(image) => el().size(128.0, 96.0).radius(6.0).pixels(image.pixels()),
            None => el()
                .size(128.0, 96.0)
                .radius(6.0)
                .fill(c.layer_02)
                .a11y_hidden(),
        };
        grid = grid.child(
            rune::row()
                .key(format!("gif-{i}"))
                .role("button")
                .label(gif.title.clone())
                .focusable(true)
                .cursor(rune::Cursor::Pointer)
                .on_press(move |s: &mut State| s.insert_gif(&target))
                .child(thumb),
        );
    }
    let status = if s.gif_busy {
        "Loading GIFs…"
    } else if s.gif_results.as_ref().is_some_and(|r| r.is_empty()) {
        "No GIFs found"
    } else if s.giphy_key.is_none() {
        "GIF search is not configured"
    } else {
        ""
    };
    let body = col()
        .w(284.0)
        .gap(8.0)
        .child(
            rune::row()
                .w_full()
                .h(28.0)
                .px(8.0)
                .radius(6.0)
                .fill(c.layer_02)
                .center_y()
                .child(
                    rune::text_input(&s.gif_query, k.ty.small)
                        .key("gif-query")
                        .label("Search GIFs")
                        .single_line()
                        .grow(1.0)
                        .min_w(0.0)
                        .color(c.text_base)
                        .placeholder("Search GIFs", c.text_muted)
                        .caret(s.caret(c.text_base), k.selection())
                        .on_edit(|s: &mut State| &mut s.gif_query)
                        .on_submit(|s: &mut State, _| {
                            let query = s.gif_query.text.trim().to_owned();
                            if query.is_empty() {
                                s.load_gifs(None);
                            } else {
                                s.load_gifs(Some(query));
                            }
                        }),
                ),
        )
        .child(
            col()
                .key("gif-grid")
                .h(220.0)
                .scroll(rune::ScrollSpec {
                    stick_bottom: false,
                })
                .child(grid),
        )
        .children((!status.is_empty()).then(|| text(status).font(k.ty.small).color(c.text_muted)));
    let surface = rune_kit::popover::raised(k, body.padding(8.0), k.radius.md);
    layer.push(rune_kit::scrim("gif-picker-scrim", |s: &mut State| {
        s.close_gif_picker()
    }));
    layer.push(rune_kit::popover::anchored(
        k,
        surface,
        "gif-picker-open",
        rune_kit::Placement::TopStart,
        4.0,
    ));
}

pub(super) fn mention_popover(s: &State, k: &rune_kit::Kit, layer: &mut Vec<El>) {
    let Some((start, users)) = s.mention_matches() else {
        return;
    };
    let c = &k.c;
    let mut rows = col().key("mention-list").w(240.0).gap(2.0);
    let selected = s.mention_selected.min(users.len() - 1);
    for (i, (user, name)) in users.into_iter().enumerate() {
        let target = user.clone();
        rows = rows.child(
            rune::row()
                .key(format!("mention-{user}"))
                .role("button")
                .label(format!("{name} @{user}"))
                .w_full()
                .h(28.0)
                .px(8.0)
                .gap(8.0)
                .center_y()
                .radius(6.0)
                .hover(c.hover)
                .fill(if i == selected {
                    c.layer_03
                } else {
                    c.layer_02
                })
                .focusable(true)
                .cursor(rune::Cursor::Pointer)
                .on_press_tx(move |s: &mut State, tx| {
                    s.accept_mention(start, &target);
                    tx.focus("input", false);
                })
                .child(
                    text(name)
                        .font(k.ty.small_medium)
                        .color(c.text_base)
                        .truncate()
                        .a11y_hidden(),
                )
                .child(
                    text(format!("@{user}"))
                        .font(k.ty.small)
                        .color(c.text_muted)
                        .truncate()
                        .a11y_hidden(),
                ),
        );
    }
    layer.push(rune_kit::popover::anchored(
        k,
        rune_kit::popover::raised(k, rows.padding(4.0), k.radius.md),
        "draft",
        rune_kit::Placement::TopStart,
        4.0,
    ));
}

/// Direct-message picker: a search field over a scrollable list of teammates, where each
/// row toggles a checkbox. One selected person opens a direct message; more open a group.
fn dm_picker(s: &State, k: &rune_kit::Kit) -> El {
    let c = &k.c;
    let people = s.new_dm_matches();
    let mut rows = col().key("dm-list").w_full().gap(2.0);
    if people.is_empty() {
        let status = if s.team_users.is_empty() {
            "Loading people…"
        } else {
            "No matching people"
        };
        rows = rows.child(text(status).font(k.ty.small).color(c.text_muted));
    }
    for (username, name) in people {
        let selected = s.new_selected.contains(&username);
        let target = username.clone();
        let check = rune_kit::Checkbox::new(selected)
            .hide_label()
            .build(k)
            .a11y_hidden();
        rows = rows.child(
            hbox()
                .key(format!("dm-{username}"))
                .role("checkbox")
                .label(format!("{name} @{username}"))
                .w_full()
                .h(32.0)
                .px(8.0)
                .gap(8.0)
                .center_y()
                .radius(k.radius.md)
                .hover(c.hover)
                .focusable(true)
                .cursor(rune::Cursor::Pointer)
                .on_press(move |s: &mut State| s.toggle_new_user(&target))
                .child(check)
                .child(
                    text(name)
                        .font(k.ty.small_medium)
                        .color(c.text_base)
                        .truncate()
                        .grow(1.0)
                        .a11y_hidden(),
                )
                .child(
                    text(format!("@{username}"))
                        .font(k.ty.small)
                        .color(c.text_muted)
                        .truncate()
                        .a11y_hidden(),
                ),
        );
    }
    let count = match s.new_selected.len() {
        0 => "Select one or more people".to_owned(),
        1 => "1 selected".to_owned(),
        n => format!("{n} selected"),
    };
    col()
        .w_full()
        .gap(8.0)
        .child(
            rune_kit::TextInput::new(&s.new_search)
                .label("Search people")
                .placeholder("Search people")
                .width(None)
                .height(32.0)
                .on_edit(|s: &mut State| &mut s.new_search)
                .on_submit(|s: &mut State, _| s.submit_new())
                .build(k)
                .key("new-search"),
        )
        .child(
            col()
                .key("dm-scroll")
                .w_full()
                .h(240.0)
                .scroll(rune::ScrollSpec {
                    stick_bottom: false,
                })
                .scroll_bar_styled(ScrollBarStyle::scroll_view(k))
                .child(rows),
        )
        .child(text(count).font(k.ty.small).color(c.text_muted))
}

pub(super) fn new_dialog(s: &State, layer: &mut Vec<El>, k: &rune_kit::Kit) {
    if let Some(kind) = s.new_dialog {
        let (title, action) = match kind {
            NewKind::Channel => ("Create channel", "Create"),
            NewKind::Dm => ("Start direct message", "Start"),
        };
        let mut body = match kind {
            NewKind::Channel => col().w_full().gap(8.0).px(16.0).pb(16.0).child(
                rune_kit::TextInput::new(&s.new_name)
                    .label("Channel name")
                    .placeholder("Channel name")
                    .width(None)
                    .height(32.0)
                    .on_edit(|s: &mut State| &mut s.new_name)
                    .on_submit(|s: &mut State, _| s.submit_new())
                    .build(k)
                    .key("new-name"),
            ),
            NewKind::Dm => col()
                .w_full()
                .gap(8.0)
                .px(16.0)
                .pb(16.0)
                .child(dm_picker(s, k)),
        };
        let empty = match kind {
            NewKind::Channel => s.new_name.text.trim().is_empty(),
            NewKind::Dm => s.new_selected.is_empty(),
        };
        if let Some(error) = &s.new_error {
            body = body.child(text(error.clone()).font(k.ty.small).color(k.c.danger.fg));
        }
        body = body.child(hbox().w_full().justify_end().child(button_as(
            rune_kit::ButtonVariant::Submit,
            "new-submit",
            action,
            s.new_busy || empty,
            |s| s.submit_new(),
        )));
        rune_kit::Dialog::new("new-dialog", title)
            .open(true)
            .width(360.0)
            .fit()
            .on_close(|s: &mut State| s.close_new())
            .child(body)
            .build(k, layer);
    }
}
