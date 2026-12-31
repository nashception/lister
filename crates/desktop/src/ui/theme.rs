use container::Style;
use iced::overlay::menu;
use iced::theme::palette::Extended;
use iced::widget::{button, container, pick_list, scrollable, text, text_input};
use iced::{Background, Border, Color, Shadow, Theme, Vector, border};

/// The theme's extended palette, with the chosen accent used as "primary".
/// Hover/pressed shades and readable text colors are derived automatically.
fn ext(theme: &Theme) -> Extended {
    let palette = theme.palette();
    let primary = palette.text;
    Extended::generate(iced::theme::Palette { primary, ..palette })
}

const RADIUS: f32 = 12.0;
const RADIUS_SMALL: f32 = 8.0;

const fn alpha(color: Color, a: f32) -> Color {
    Color { a, ..color }
}

/// Secondary text color: the theme's text color, softened.
const fn muted_color(p: &Extended) -> Color {
    alpha(p.background.base.text, 0.6)
}

/// Thin border color that works on both light and dark themes.
const fn outline(p: &Extended) -> Color {
    p.background.weak.color
}

fn soft_shadow(p: &Extended, strength: f32) -> Shadow {
    let a = if p.is_dark { 0.45 } else { 0.10 };

    Shadow {
        color: alpha(Color::BLACK, a * strength),
        offset: Vector::new(0.0, 4.0 * strength),
        blur_radius: 16.0 * strength,
    }
}

fn bordered(p: &Extended, radius: f32) -> Border {
    Border {
        color: outline(p),
        width: 1.0,
        radius: border::radius(radius),
    }
}

// ---------------------------------------------------------------- containers

/// Rounded, softly elevated panel that holds a whole page.
#[must_use]
pub fn card(theme: &Theme) -> Style {
    let p = ext(theme);

    Style {
        background: Some(Background::Color(p.background.weakest.color)),
        border: bordered(&p, RADIUS),
        shadow: soft_shadow(&p, 1.0),
        ..Default::default()
    }
}

/// Pill-shaped track behind the navigation tabs.
#[must_use]
pub fn tab_track(theme: &Theme) -> Style {
    let p = ext(theme);

    Style {
        background: Some(Background::Color(p.background.weaker.color)),
        border: Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: border::radius(RADIUS + 6.0),
        },
        ..Default::default()
    }
}

/// Header row of the file table (rounded on top only).
#[must_use]
pub fn table_header(theme: &Theme) -> Style {
    let p = ext(theme);

    Style {
        background: Some(Background::Color(p.background.weaker.color)),
        border: Border {
            radius: border::top(RADIUS_SMALL),
            ..Border::default()
        },
        ..Default::default()
    }
}

/// Body of the file table: outline with rounded bottom corners.
#[must_use]
pub fn table_body(theme: &Theme) -> Style {
    let p = ext(theme);

    Style {
        border: bordered(&p, RADIUS_SMALL),
        ..Default::default()
    }
}

/// Zebra striping for table rows.
pub fn table_row(index: usize) -> impl Fn(&Theme) -> Style {
    move |theme| {
        let p = ext(theme);
        Style {
            background: (index % 2 == 1)
                .then(|| Background::Color(alpha(p.background.weaker.color, 0.5))),
            border: Border {
                radius: RADIUS_SMALL.into(),
                ..Default::default()
            },
            ..Default::default()
        }
    }
}

// --------------------------------------------------------------------- text

#[must_use]
pub fn muted(theme: &Theme) -> text::Style {
    let p = ext(theme);

    text::Style {
        color: Some(muted_color(&p)),
    }
}

#[must_use]
pub fn heading(theme: &Theme) -> text::Style {
    let p = ext(theme);

    text::Style {
        color: Some(p.background.base.text),
    }
}

// ------------------------------------------------------------------ buttons

fn button_style(
    background: Option<Color>,
    text_color: Color,
    border_color: Color,
    radius: f32,
    shadow: Shadow,
) -> button::Style {
    button::Style {
        background: background.map(Background::Color),
        text_color,
        border: Border {
            color: border_color,
            width: 1.0,
            radius: border::radius(radius),
        },
        shadow,
        snap: true,
    }
}

fn filled(
    p: &Extended,
    status: button::Status,
    pair: iced::theme::palette::Pair,
    hover: iced::theme::palette::Pair,
    pressed: iced::theme::palette::Pair,
) -> button::Style {
    let make = |pair: iced::theme::palette::Pair, shadow| {
        button_style(
            Some(pair.color),
            pair.text,
            pair.color,
            RADIUS_SMALL,
            shadow,
        )
    };

    match status {
        button::Status::Active => make(pair, soft_shadow(p, 0.5)),
        button::Status::Hovered => make(hover, soft_shadow(p, 0.9)),
        button::Status::Pressed => make(pressed, Shadow::default()),
        button::Status::Disabled => button_style(
            Some(p.background.weaker.color),
            muted_color(p),
            p.background.weaker.color,
            RADIUS_SMALL,
            Shadow::default(),
        ),
    }
}

/// Filled accent button for the main action of a screen.
#[must_use]
pub fn primary_button(theme: &Theme, status: button::Status) -> button::Style {
    let p = ext(theme);

    filled(&p, status, p.primary.base, p.primary.strong, p.primary.weak)
}

/// Red filled button for destructive actions.
#[must_use]
pub fn danger_button(theme: &Theme, status: button::Status) -> button::Style {
    let p = ext(theme);

    filled(&p, status, p.danger.base, p.danger.strong, p.danger.weak)
}

/// Quiet outlined button for secondary actions.
#[must_use]
pub fn ghost_button(theme: &Theme, status: button::Status) -> button::Style {
    let p = ext(theme);
    let text_color = p.background.base.text;

    match status {
        button::Status::Active => button_style(
            None,
            text_color,
            outline(&p),
            RADIUS_SMALL,
            Shadow::default(),
        ),
        button::Status::Hovered => button_style(
            Some(p.background.weaker.color),
            text_color,
            p.primary.base.color,
            RADIUS_SMALL,
            Shadow::default(),
        ),
        button::Status::Pressed => button_style(
            Some(p.background.weak.color),
            text_color,
            p.primary.base.color,
            RADIUS_SMALL,
            Shadow::default(),
        ),
        button::Status::Disabled => button_style(
            None,
            alpha(text_color, 0.35),
            alpha(outline(&p), 0.5),
            RADIUS_SMALL,
            Shadow::default(),
        ),
    }
}

/// Navigation tab: the active one is filled, the others blend into the track.
pub fn tab_button(active: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |theme, status| {
        let p = ext(theme);
        let radius = RADIUS + 2.0;

        match (active, status) {
            (true, _) => button_style(
                Some(p.primary.base.color),
                p.primary.base.text,
                Color::TRANSPARENT,
                radius,
                soft_shadow(&p, 0.5),
            ),
            (false, button::Status::Hovered | button::Status::Pressed) => button_style(
                Some(p.background.weak.color),
                p.background.base.text,
                Color::TRANSPARENT,
                radius,
                Shadow::default(),
            ),
            (false, _) => button_style(
                None,
                muted_color(&p),
                Color::TRANSPARENT,
                radius,
                Shadow::default(),
            ),
        }
    }
}

// ------------------------------------------------------------------- inputs

#[must_use]
pub fn input(theme: &Theme, status: text_input::Status) -> text_input::Style {
    let p = ext(theme);

    let border_color = match status {
        text_input::Status::Focused { .. } => p.primary.base.color,
        text_input::Status::Hovered => p.background.strong.color,
        _ => outline(&p),
    };

    text_input::Style {
        background: Background::Color(p.background.base.color),
        border: Border {
            color: border_color,
            width: if matches!(status, text_input::Status::Focused { .. }) {
                2.0
            } else {
                1.0
            },
            radius: border::radius(RADIUS_SMALL),
        },
        icon: muted_color(&p),
        placeholder: alpha(muted_color(&p), 0.8),
        value: p.background.base.text,
        selection: alpha(p.primary.base.color, 0.35),
    }
}

#[must_use]
pub fn picker(theme: &Theme, status: pick_list::Status) -> pick_list::Style {
    let p = ext(theme);

    let border_color = match status {
        pick_list::Status::Opened { .. } => p.primary.base.color,
        pick_list::Status::Hovered => p.background.strong.color,
        pick_list::Status::Active => outline(&p),
    };

    pick_list::Style {
        text_color: p.background.base.text,
        placeholder_color: muted_color(&p),
        handle_color: muted_color(&p),
        background: Background::Color(p.background.base.color),
        border: Border {
            color: border_color,
            width: 1.0,
            radius: border::radius(RADIUS_SMALL),
        },
    }
}

#[must_use]
pub fn menu(theme: &Theme) -> menu::Style {
    let p = ext(theme);

    menu::Style {
        background: Background::Color(p.background.base.color),
        border: bordered(&p, RADIUS_SMALL),
        text_color: p.background.base.text,
        selected_text_color: p.primary.base.text,
        selected_background: Background::Color(p.primary.base.color),
        shadow: soft_shadow(&p, 0.8),
    }
}

#[must_use]
pub fn scroll_bar(theme: &Theme, status: scrollable::Status) -> scrollable::Style {
    let p = ext(theme);

    let rail = scrollable::Rail {
        background: Some(Background::Color(p.background.weaker.color)),
        border: bordered(&p, 6.0),
        scroller: scrollable::Scroller {
            background: Background::Color(p.background.strong.color),
            border: bordered(&p, 6.0),
        },
    };

    scrollable::Style {
        container: Style::default(),
        vertical_rail: rail,
        horizontal_rail: rail,
        gap: None,
        auto_scroll: scrollable::default(theme, status).auto_scroll,
    }
}

// ------------------------------------------------------------- scan widgets

/// Folder button: filled while selected.
pub fn toggle_button(active: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |theme, status| {
        if active {
            primary_button(theme, status)
        } else {
            ghost_button(theme, status)
        }
    }
}

/// Background for a selected scan row.
#[must_use]
pub fn selected_row(theme: &Theme) -> Style {
    let p = ext(theme);

    Style {
        background: Some(Background::Color(alpha(p.primary.base.color, 0.18))),
        border: bordered(&p, RADIUS_SMALL),
        ..Default::default()
    }
}
