// Interface du launcher, sur le modèle des menus de RDR2. La logique d'installation reste dans main.rs.
use super::*;
use eframe::egui::*;
use std::{
    sync::{mpsc, OnceLock},
    time::{Duration, Instant},
};

const RED: Color32 = Color32::from_rgb(190, 8, 8);
const HOT: Color32 = Color32::from_rgb(236, 8, 6);
const SUN: Color32 = Color32::from_rgb(246, 160, 44);
const BONE: Color32 = Color32::from_rgb(240, 236, 230);
const ASH: Color32 = Color32::from_rgb(176, 168, 162);
const INK: Color32 = Color32::BLACK;
const EDGE: f32 = 56.;
const PAD: f32 = 16.;
/// Temps laissé pour annuler avant que le jeu soit lancé.
const WAIT: Duration = Duration::from_secs(5);
const TABS: [&str; 6] = [
    "JOUER",
    "INSTALLATION",
    "RÉGLAGES",
    "SAUVEGARDES",
    "DIAGNOSTIC",
    "GUIDE",
];
// Indices dans OPT, avec l'effet de chaque option.
const STORY: [(usize, &str); 7] = [
    (1, "Ton partenaire est appelé au début d’une mission."),
    (2, "L’invité voit les objectifs et le GPS."),
    (3, "Les consignes de mission s’affichent."),
    (4, "Vous regardez les cinématiques ensemble."),
    (5, "Les conversations et les sous-titres sont synchronisés."),
    (9, "L’invité peut rejoindre l’histoire en cours."),
    (8, "L’invité joue un membre du gang pendant les missions."),
];
const WORLD: [(usize, &str); 6] = [
    (0, "Vous partagez le monde et le chapitre de l’hôte."),
    (
        6,
        "La pause de l’hôte vaut pour les deux pendant les missions.",
    ),
    (7, "Les ralentis touchent les deux joueurs."),
    (12, ""),
    (13, ""),
    (14, ""),
];
const TRIAL: [(usize, &str); 2] = [
    (
        10,
        "Fonction à l’essai. Faites le même choix chez les deux joueurs.",
    ),
    (11, "Fonction à l’essai. Nécessite les mondes locaux."),
];
const KEY_NAMES: [&str; 4] = [
    "Signaler un point",
    "Liste du groupe",
    "Groupe de mission",
    "Emotes",
];
const PROFILES: [(&str, u32); 2] = [("Standard", 70), ("Longue distance", 100)];

fn still() -> bool {
    static S: OnceLock<bool> = OnceLock::new();
    *S.get_or_init(|| {
        #[link(name = "user32")]
        extern "system" {
            fn SystemParametersInfoW(a: u32, b: u32, c: *mut i32, d: u32) -> i32;
        }
        let mut on = 1;
        // SPI_GETCLIENTAREAANIMATION écrit un BOOL dans le pointeur fourni.
        unsafe { SystemParametersInfoW(0x1042, 0, &mut on, 0) != 0 && on == 0 }
    })
}
fn quick(t: f32) -> f32 {
    if still() {
        0.
    } else {
        t
    }
}
fn head(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("titre".into()))
}
fn text(size: f32) -> FontId {
    FontId::proportional(size)
}
fn fade(a: f32) -> Color32 {
    Color32::WHITE.gamma_multiply(a)
}
fn whole() -> Rect {
    Rect::from_min_max(Pos2::ZERO, pos2(1., 1.))
}
fn say(u: &mut Ui, t: &str, size: f32, c: Color32) -> Response {
    u.add(Label::new(RichText::new(tr(t)).size(size).color(c)).wrap())
}

#[derive(Clone)]
struct Kit {
    home: TextureHandle,
    page: TextureHandle,
    coop: TextureHandle,
    online: TextureHandle,
    panel: TextureHandle,
    row: TextureHandle,
}
impl Kit {
    fn new(ctx: &Context) -> Self {
        let load = |n: &str, b: &[u8]| {
            let i = eframe::icon_data::from_png_bytes(b).expect("image intégrée");
            let size = [i.width as usize, i.height as usize];
            ctx.load_texture(
                n,
                ColorImage::from_rgba_unmultiplied(size, &i.rgba),
                TextureOptions::LINEAR.with_mipmap_mode(Some(TextureFilter::Linear)),
            )
        };
        Self {
            home: load("home", include_bytes!("../assets/home.png")),
            page: load("page", include_bytes!("../assets/page.png")),
            coop: load("coop", include_bytes!("../assets/coop.png")),
            online: load("online", include_bytes!("../assets/online.png")),
            panel: load("panel", include_bytes!("../assets/panel.png")),
            row: load("row", include_bytes!("../assets/row.png")),
        }
    }
}
fn theme(ctx: &Context) {
    let mut f = FontDefinitions::default();
    let spare = f.families[&FontFamily::Proportional].clone();
    let titre = include_bytes!("../assets/titre.ttf").as_slice();
    let texte = include_bytes!("../assets/KellySlab-Regular.ttf").as_slice();
    for (n, b, fam) in [
        ("titre", titre, FontFamily::Name("titre".into())),
        ("texte", texte, FontFamily::Proportional),
    ] {
        f.font_data
            .insert(n.into(), FontData::from_static(b).into());
        let mut list = spare.clone();
        list.insert(0, n.into());
        f.families.insert(fam, list);
    }
    ctx.set_fonts(f);
    ctx.set_theme(Theme::Dark);
    ctx.all_styles_mut(|s| {
        s.animation_time = quick(0.12);
        s.spacing.item_spacing = vec2(10., 4.);
        s.spacing.scroll = style::ScrollStyle::thin();
        s.spacing.slider_rail_height = 4.;
        let v = &mut s.visuals;
        v.override_text_color = Some(BONE);
        v.selection.bg_fill = RED;
        v.selection.stroke = Stroke::new(1_f32, BONE);
        v.text_cursor.stroke = Stroke::new(2_f32, HOT);
        v.extreme_bg_color = INK;
        v.slider_trailing_fill = true;
        v.handle_shape = style::HandleShape::Rect { aspect_ratio: 0.4 };
        for (w, c) in [
            (&mut v.widgets.inactive, BONE),
            (&mut v.widgets.hovered, Color32::WHITE),
            (&mut v.widgets.active, Color32::WHITE),
        ] {
            w.corner_radius = CornerRadius::ZERO;
            w.bg_fill = c;
            w.fg_stroke = Stroke::new(1_f32, c);
            w.bg_stroke = Stroke::NONE;
        }
        // Le rail des curseurs reprend cette couleur sous le remplissage rouge.
        v.widgets.inactive.bg_fill = Color32::from_rgb(92, 86, 83);
    });
}
fn cover(p: &Painter, r: Rect, t: &TextureHandle, a: f32) {
    let (x, y) = (r.aspect_ratio(), t.aspect_ratio());
    let (w, h) = if x > y { (1., y / x) } else { (x / y, 1.) };
    let uv = Rect::from_center_size(pos2(0.5, 0.5), vec2(w, h));
    p.image(t.id(), r, uv, fade(a));
}
fn ring(u: &Ui, r: Rect, s: &Response) {
    if s.has_focus() {
        u.painter()
            .rect_stroke(r, 0., Stroke::new(2_f32, SUN), StrokeKind::Inside);
    }
}
/// Trait tiré à la main : il ondule d'une fraction de pixel.
fn hand(a: Pos2, b: Pos2, out: &mut Vec<Pos2>) {
    let d = b - a;
    let n = (d.length() / 18.).ceil().max(1.) as usize;
    let side = d.normalized().rot90();
    for i in 0..n {
        let k = i as f32 * 2.3 + a.x * 0.13 + a.y * 0.07;
        out.push(a + d * (i as f32 / n as f32) + side * (k.sin() * 0.45));
    }
}
fn outline(p: &Painter, r: Rect, c: Color32) {
    let mut v = vec![];
    for (a, b) in [
        (r.left_top(), r.right_top()),
        (r.right_top(), r.right_bottom()),
        (r.right_bottom(), r.left_bottom()),
        (r.left_bottom(), r.left_top()),
    ] {
        hand(a, b, &mut v);
    }
    p.add(Shape::closed_line(v, Stroke::new(3_f32, c)));
}
fn rule(u: &mut Ui) {
    let (r, _) = u.allocate_exact_size(vec2(u.available_width(), 7.), Sense::hover());
    let mut v = vec![];
    hand(r.left_center(), r.right_center(), &mut v);
    v.push(r.right_center());
    let line = Stroke::new(1.6_f32, Color32::from_white_alpha(150));
    u.painter().add(Shape::line(v, line));
}
/// Cadre orné des en-têtes de menu : double filet, coins rentrants et feuille à trois pétales.
fn header(u: &mut Ui, t: &str) {
    let t = tr(t);
    let (r, _) = u.allocate_exact_size(vec2(u.available_width(), 82.), Sense::hover());
    let r = r.shrink(2.);
    let p = u.painter();
    let corners = [
        (r.left_top(), 90_f32),
        (r.right_top(), 180.),
        (r.right_bottom(), 270.),
        (r.left_bottom(), 0.),
    ];
    for (gap, q) in [(0_f32, 16_f32), (5., 21.)] {
        // Les deux arcs partagent le coin comme centre, donc l'écart reste constant.
        let cut = (gap / q).asin().to_degrees();
        let mut v = vec![];
        for (c, from) in corners {
            for i in 0..=8 {
                let a = (from - cut - (90. - 2. * cut) * i as f32 / 8.).to_radians();
                v.push(c + vec2(a.cos(), a.sin()) * q);
            }
        }
        p.add(Shape::closed_line(v, Stroke::new(2_f32, BONE)));
    }
    for (c, _) in corners {
        let to = r.center() - c;
        let d = vec2(to.x.signum(), to.y.signum());
        let base = vec2(8.6, 8.6);
        for tip in [vec2(0.5, 0.5), vec2(10.5, -0.5), vec2(-0.5, 10.5)] {
            let mid = base + (tip - base) * 0.55;
            let side = (tip - base).normalized().rot90() * 2.1;
            let v = [base, mid + side, tip, mid - side].map(|q| c + q * d);
            p.add(Shape::convex_polygon(v.to_vec(), BONE, Stroke::NONE));
        }
    }
    p.text(
        r.center(),
        Align2::CENTER_CENTER,
        t,
        head(44.),
        Color32::WHITE,
    );
}
fn twice(u: &Ui) -> bool {
    u.input(|i| i.pointer.button_double_clicked(PointerButton::Primary))
}
fn section(u: &mut Ui, t: &str) {
    let t = tr(t);
    u.add_space(20.);
    let (r, _) = u.allocate_exact_size(vec2(u.available_width(), 28.), Sense::hover());
    u.painter().text(
        r.center(),
        Align2::CENTER_CENTER,
        t.to_uppercase(),
        head(23.),
        BONE,
    );
    rule(u);
}
fn tick(p: &Painter, c: Pos2, col: Color32) {
    for pts in [
        [(-7., 0.5), (-4.5, -1.), (-2., 3.), (-2.4, 6.5)],
        [(-3.2, 4.5), (8.5, -8.), (-1.2, 6.5), (-2.4, 6.5)],
    ] {
        let v = pts.iter().map(|(x, y)| c + vec2(*x, *y)).collect();
        p.add(Shape::convex_polygon(v, col, Stroke::NONE));
    }
}
fn cross(p: &Painter, c: Pos2, col: Color32) {
    for y in [-4.5, 4.5] {
        let ends = [c + vec2(-4.5, -y), c + vec2(4.5, y)];
        p.line_segment(ends, Stroke::new(2.4_f32, col));
    }
}
fn chevron(p: &Painter, c: Pos2, dir: f32, col: Color32) {
    for y in [-6.5, 6.5] {
        let v = [(-5., y), (0.5, y), (6., 0.), (0.5, 0.)]
            .map(|(x, y): (f32, f32)| c + vec2(x * dir, y));
        p.add(Shape::convex_polygon(v.to_vec(), col, Stroke::NONE));
    }
}
fn strip(u: &Ui, r: Rect) {
    if let Some(t) = u.data(|d| d.get_temp::<TextureId>(Id::new("ligne"))) {
        u.painter().image(t, r, whole(), Color32::WHITE);
    }
}
/// Ligne active du menu : une seule à la fois, comptée pour l'affichage « 3 sur 5 ».
#[derive(Clone, Default)]
struct Rank {
    tab: usize,
    sel: Option<Id>,
    next: Option<Id>,
    focus: Option<Id>,
    at: usize,
    n: usize,
}
impl Rank {
    fn with<T>(ctx: &Context, f: impl FnOnce(&mut Rank) -> T) -> T {
        ctx.data_mut(|d| f(d.get_temp_mut_or_default(Id::new("rang"))))
    }
    /// À appeler au début de chaque image. Les flèches et Entrée partent de la ligne active.
    fn begin(ctx: &Context, tab: usize) {
        let busy = ctx.memory(|m| m.focused().is_some());
        let sel = Self::with(ctx, |k| {
            if k.tab != tab {
                *k = Rank {
                    tab,
                    ..Default::default()
                };
            }
            k.sel = k.next.take().or(k.sel);
            k.at = 0;
            if !busy {
                k.focus = None;
            }
            k.n = 0;
            k.sel
        });
        let keys = [Key::ArrowUp, Key::ArrowDown, Key::Enter];
        if let Some(id) = sel {
            if !busy && ctx.input(|i| keys.iter().any(|k| i.key_pressed(*k))) {
                ctx.memory_mut(|m| m.request_focus(id));
            }
        }
    }
}
/// Compte la ligne et l'encadre de rouge si elle est active. `first` la choisit par défaut.
fn active(u: &Ui, r: Rect, s: &Response, first: bool) {
    let moved = u.input(|i| i.events.iter().any(|e| matches!(e, Event::PointerMoved(_))))
        && u.rect_contains_pointer(r);
    let take = u.is_enabled() && (moved || s.clicked());
    let has = s.has_focus();
    let (on, new) = Rank::with(u.ctx(), |k| {
        k.n += 1;
        // egui ne signale pas le gain de focus obtenu avec les flèches.
        let focused = has && k.focus != Some(s.id);
        if has {
            k.focus = Some(s.id);
        }
        let take = take || focused;
        let new = (take && k.sel != Some(s.id)) || (first && k.sel.is_none() && k.next.is_none());
        if new {
            k.next = Some(s.id);
        }
        let on = k.sel == Some(s.id);
        if on {
            k.at = k.n;
        }
        (on, new)
    });
    if new {
        u.ctx().request_repaint();
    }
    if on && u.is_enabled() {
        outline(u.painter(), r.expand2(vec2(2., 0.)), HOT);
    }
}
/// Filet de fin de menu, avec une note à gauche et la position à droite.
fn close(u: &mut Ui, note: &str) {
    let note = tr(note);
    rule(u);
    let (r, _) = u.allocate_exact_size(vec2(u.available_width(), 20.), Sense::hover());
    let (at, n) = Rank::with(u.ctx(), |k| (k.at, k.n));
    let p = u.painter();
    p.text(r.left_center(), Align2::LEFT_CENTER, note, text(16.), ASH);
    if at > 0 {
        let t = tf("{} sur {}", &[&at, &n]);
        p.text(r.right_center(), Align2::RIGHT_CENTER, t, text(16.), ASH);
    }
}
enum End<'a> {
    Nothing,
    Text(&'a str),
    Pick(&'a str),
    Check(bool),
    Mark(&'a str, bool),
}
/// Ligne de menu. Le second résultat vaut -1 ou 1 quand on change une valeur entre chevrons.
fn item(u: &mut Ui, label: &str, end: End, h: f32, main: bool) -> (Response, i32) {
    let label = tr(label);
    let (r, s) = u.allocate_exact_size(vec2(u.available_width(), h), Sense::click());
    let on = u.is_enabled();
    s.widget_info(|| match end {
        End::Check(v) | End::Mark(_, v) => WidgetInfo::selected(WidgetType::Checkbox, on, v, label),
        End::Text(t) | End::Pick(t) => {
            WidgetInfo::labeled(WidgetType::Button, on, format!("{label} : {}", tr(t)))
        }
        End::Nothing => WidgetInfo::labeled(WidgetType::Button, on, label),
    });
    let hot = on && (s.hovered() || s.has_focus());
    strip(u, r);
    let p = u.painter();
    let font = if h > 44. { head(h * 0.5) } else { text(20.) };
    p.text(
        pos2(r.left() + PAD, r.center().y),
        Align2::LEFT_CENTER,
        label,
        font,
        Color32::WHITE,
    );
    let right = pos2(r.right() - PAD, r.center().y);
    let mark = right - vec2(8., 0.);
    let mut step = 0;
    match end {
        End::Nothing => (),
        End::Text(t) => {
            let t = tr(t);
            p.text(right, Align2::RIGHT_CENTER, t, text(18.), ASH);
        }
        End::Check(v) => {
            if v {
                tick(p, mark, Color32::WHITE);
            }
        }
        End::Mark(t, v) => {
            let at = right - vec2(28., 0.);
            p.text(at, Align2::RIGHT_CENTER, t, text(17.), ASH);
            if v {
                tick(p, mark, Color32::WHITE);
            }
        }
        End::Pick(t) => {
            let t = tr(t);
            let c = if hot { Color32::WHITE } else { BONE };
            chevron(p, right - vec2(6., 0.), 1., c);
            let at = right - vec2(22., 0.);
            let q = p.text(at, Align2::RIGHT_CENTER, t, text(20.), BONE);
            chevron(p, pos2(q.left() - 16., right.y), -1., c);
            if s.clicked() {
                let back = s
                    .interact_pointer_pos()
                    .is_some_and(|m| m.x < q.center().x && m.x > q.left() - 30.);
                step = if back { -1 } else { 1 };
            }
            if s.has_focus() {
                let keep = EventFilter {
                    horizontal_arrows: true,
                    ..Default::default()
                };
                u.memory_mut(|m| m.set_focus_lock_filter(s.id, keep));
                u.input(|i| {
                    step += i.key_pressed(Key::ArrowRight) as i32;
                    step -= i.key_pressed(Key::ArrowLeft) as i32;
                });
            }
        }
    }
    active(u, r, &s, main);
    (s.on_hover_cursor(CursorIcon::PointingHand), step)
}
/// Ligne d'information, sans action.
fn info(u: &mut Ui, label: &str, value: &str, state: Option<bool>) {
    let (label, value) = (tr(label), tr(value));
    let (r, _) = u.allocate_exact_size(vec2(u.available_width(), 36.), Sense::hover());
    strip(u, r);
    let p = u.painter();
    let c = if state == Some(false) { ASH } else { BONE };
    let left = pos2(r.left() + PAD, r.center().y);
    let right = pos2(r.right() - PAD, r.center().y);
    p.text(left, Align2::LEFT_CENTER, label, text(19.), c);
    p.text(right, Align2::RIGHT_CENTER, value, head(21.), BONE);
    match state {
        Some(true) => tick(p, right - vec2(8., 0.), Color32::WHITE),
        Some(false) => cross(p, right - vec2(6., 0.), HOT),
        None => (),
    }
}
fn field(u: &mut Ui, label: &str, s: &mut String, w: f32, limit: usize) {
    let label = tr(label);
    let (r, _) = u.allocate_exact_size(vec2(u.available_width(), 40.), Sense::hover());
    strip(u, r);
    let left = pos2(r.left() + PAD, r.center().y);
    u.painter()
        .text(left, Align2::LEFT_CENTER, label, text(20.), Color32::WHITE);
    let b = Rect::from_min_max(
        pos2(r.right() - PAD - w, r.top() + 5.),
        r.max - vec2(PAD, 5.),
    );
    u.painter().line_segment(
        [b.left_bottom(), b.right_bottom()],
        Stroke::new(1_f32, Color32::from_rgb(120, 112, 108)),
    );
    let e = u.new_child(UiBuilder::new().max_rect(b)).put(
        b,
        TextEdit::singleline(s)
            .margin(Margin::ZERO)
            .frame(false)
            .font(text(20.))
            .char_limit(limit)
            .horizontal_align(Align::RIGHT)
            .vertical_align(Align::Center)
            .desired_width(w),
    );
    let on = u.is_enabled();
    e.widget_info(|| WidgetInfo::labeled(WidgetType::TextEdit, on, label));
    if e.has_focus() {
        // Haut et bas changent de ligne, gauche et droite restent dans le texte.
        let keep = EventFilter {
            horizontal_arrows: true,
            ..Default::default()
        };
        u.memory_mut(|m| m.set_focus_lock_filter(e.id, keep));
    }
    active(u, r, &e, false);
}
fn slider(u: &mut Ui, label: &str, v: &mut u32, range: std::ops::RangeInclusive<u32>, unit: &str) {
    let label = tr(label);
    let (r, _) = u.allocate_exact_size(vec2(u.available_width(), 40.), Sense::hover());
    strip(u, r);
    let p = u.painter().clone();
    let left = pos2(r.left() + PAD, r.center().y);
    p.text(left, Align2::LEFT_CENTER, label, text(20.), Color32::WHITE);
    let w = (r.width() * 0.4).min(260.);
    let b = Rect::from_min_size(pos2(r.right() - 106. - w, r.top() + 8.), vec2(w, 24.));
    let mut c = u.new_child(UiBuilder::new().max_rect(b));
    c.spacing_mut().slider_width = w;
    let s = c.put(b, Slider::new(v, range).show_value(false));
    let right = pos2(r.right() - PAD, r.center().y);
    let t = format!("{v}{unit}");
    p.text(right, Align2::RIGHT_CENTER, t, text(20.), BONE);
    active(u, r, &s, false);
}
fn step(u: &mut Ui, i: usize, t: &str) {
    u.horizontal_top(|u| {
        let (r, _) = u.allocate_exact_size(vec2(16., 22.), Sense::hover());
        let n = (i + 1).to_string();
        u.painter()
            .text(r.left_center(), Align2::LEFT_CENTER, n, head(22.), HOT);
        say(u, t, 18., BONE);
    });
}
// Fenêtre sans cadre Windows : déplacement, bords et boutons sont gérés ici.
fn chrome(u: &mut Ui, full: Rect) {
    let ctx = u.ctx().clone();
    let max = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
    if !max {
        if let Some(p) = ctx.pointer_hover_pos() {
            use ResizeDirection::*;
            let (l, r) = (p.x < full.left() + 5., p.x > full.right() - 5.);
            let (t, b) = (p.y < full.top() + 5., p.y > full.bottom() - 5.);
            let d = match (l, r, t, b) {
                (true, _, true, _) => Some((NorthWest, CursorIcon::ResizeNwSe)),
                (_, true, _, true) => Some((SouthEast, CursorIcon::ResizeNwSe)),
                (_, true, true, _) => Some((NorthEast, CursorIcon::ResizeNeSw)),
                (true, _, _, true) => Some((SouthWest, CursorIcon::ResizeNeSw)),
                (true, ..) => Some((West, CursorIcon::ResizeHorizontal)),
                (_, true, ..) => Some((East, CursorIcon::ResizeHorizontal)),
                (_, _, true, _) => Some((North, CursorIcon::ResizeVertical)),
                (_, _, _, true) => Some((South, CursorIcon::ResizeVertical)),
                _ => None,
            };
            if let Some((d, c)) = d {
                ctx.set_cursor_icon(c);
                if ctx.input(|i| i.pointer.primary_pressed()) {
                    ctx.send_viewport_cmd(ViewportCommand::BeginResize(d));
                    return;
                }
            }
        }
    }
    let bar = Rect::from_min_size(full.min, vec2(full.width(), 76.));
    let s = u.interact(bar, Id::new("barre"), Sense::drag());
    if s.hovered() && ctx.input(|i| i.pointer.button_double_clicked(PointerButton::Primary)) {
        ctx.send_viewport_cmd(ViewportCommand::Maximized(!max));
    } else if s.drag_started_by(PointerButton::Primary) {
        ctx.send_viewport_cmd(ViewportCommand::StartDrag);
    }
    for (i, n) in ["Réduire", "Agrandir", "Fermer"].into_iter().enumerate() {
        let r = Rect::from_min_size(
            pos2(full.right() - 46. * (3 - i) as f32, full.top()),
            vec2(46., 34.),
        );
        let s = u.interact(r, Id::new(n), Sense::click());
        s.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, tr(n)));
        let p = u.painter();
        if s.hovered() {
            let c = if i == 2 {
                HOT
            } else {
                Color32::from_black_alpha(90)
            };
            p.rect_filled(r, 0., c);
        }
        let (c, k) = (r.center(), Stroke::new(1.6_f32, Color32::WHITE));
        match i {
            0 => {
                p.hline(c.x - 5.5..=c.x + 5.5, c.y, k);
            }
            1 => {
                let q = Rect::from_center_size(c, vec2(11., 11.));
                p.rect_stroke(q, 0., k, StrokeKind::Middle);
            }
            _ => {
                p.line_segment([c + vec2(-5.5, -5.5), c + vec2(5.5, 5.5)], k);
                p.line_segment([c + vec2(5.5, -5.5), c + vec2(-5.5, 5.5)], k);
            }
        }
        ring(u, r.shrink(3.), &s);
        if s.clicked() {
            ctx.send_viewport_cmd(match i {
                0 => ViewportCommand::Minimized(true),
                1 => ViewportCommand::Maximized(!max),
                _ => ViewportCommand::Close,
            });
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Mod {
    None,
    Off,
    Dated,
    On,
}
#[derive(Clone, Copy, PartialEq)]
enum Mood {
    Calm,
    Good,
    Bad,
}
struct App {
    game: Game,
    path: String,
    store: usize,
    c: Config,
    applied: Config,
    tab: usize,
    since: f64,
    msg: String,
    mood: Mood,
    hint: &'static str,
    rx: Option<mpsc::Receiver<Step>>,
    /// Choix ouvert sur l'accueil : Coop (false) ou Online (true).
    choice: Option<bool>,
    /// Présent tant que le lancement peut être annulé ; le lâcher l'annule.
    stop: Option<mpsc::Sender<()>>,
    soon: Option<Instant>,
    news: Option<mpsc::Receiver<maj::News>>,
    /// Le mod en place date d'une version précédente du launcher.
    dated: bool,
    /// Le mod a déjà été installé ici, même s'il n'est plus dans le jeu.
    known: bool,
    found: Vec<(P, usize)>,
    confirm: Option<P>,
    online: bool,
    ready: bool,
    copies: Vec<(P, String, usize)>,
    journal: Vec<(String, String)>,
    kit: Kit,
}
type R2 = Result<String, String>;
enum Step {
    Soon,
    End(R2),
}
fn saves(p: &Path) -> usize {
    fs::read_dir(p)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| {
            if e.path().is_dir() {
                saves(&e.path())
            } else {
                1
            }
        })
        .sum()
}
impl App {
    fn new(ctx: &Context, init_error: Option<String>) -> Self {
        let found = detect();
        let remembered = fs::read_to_string(data().join("jeu.txt")).unwrap_or_default();
        let mut it = remembered.lines();
        let path = P::from(it.next().unwrap_or(""));
        let i = it.next().and_then(|i| i.parse().ok()).unwrap_or(0).min(2);
        let (dir, store) = if path.join("RDR2.exe").is_file() {
            (path, i)
        } else {
            found.first().cloned().unwrap_or_default()
        };
        let game = Game { dir, store };
        let c = initial(&game);
        let path = game.dir.display().to_string();
        let lost = path.is_empty();
        let mut a = Self {
            applied: c.clone(),
            c,
            path,
            store,
            tab: lost as usize,
            since: -9.,
            msg: if lost {
                "Choisis le dossier de Red Dead Redemption 2 pour commencer.".into()
            } else {
                "Prêt à jouer.".into()
            },
            mood: Mood::Calm,
            hint: "",
            rx: None,
            choice: None,
            stop: None,
            soon: None,
            news: None,
            dated: false,
            known: false,
            found,
            confirm: None,
            online: false,
            ready: false,
            copies: vec![],
            journal: vec![],
            kit: Kit::new(ctx),
            game,
        };
        if let Some(e) = init_error {
            a.msg = e;
            a.mood = Mood::Bad;
        }
        a.refresh();
        a
    }
    fn refresh(&mut self) {
        self.ready = self.game.dir.join(DLL).exists();
        let placed = fs::read_to_string(self.game.home().join("managed"));
        self.known = placed.is_ok();
        self.dated = self.ready && placed.is_ok_and(|v| v != MOD);
        let now = self.game.current();
        if !now.is_empty() {
            self.applied = Config::read(&now);
        }
        let mut list = fs::read_dir(self.game.home().join("copies"))
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.path())
            .collect::<Vec<_>>();
        list.sort();
        self.copies = list
            .into_iter()
            .rev()
            .map(|p| {
                let t = stamp(&p.file_name().unwrap_or_default().to_string_lossy(), true);
                let n = saves(&p);
                (p, t, n)
            })
            .collect();
        self.journal = fs::read_to_string(data().join("journal.txt"))
            .unwrap_or_default()
            .lines()
            .rev()
            .take(14)
            .filter_map(|l| l.split_once("  "))
            .map(|(t, m)| {
                // Le journal garde la langue du moment ; les messages fixes suivent le choix actuel.
                let m = match ["Arrêt • ", "Arrêt : "]
                    .iter()
                    .find_map(|k| m.strip_prefix(k))
                {
                    Some(e) => tf("Arrêt : {}", &[&tr(e)]),
                    None => tr(m).to_string(),
                };
                (stamp(t, false), m)
            })
            .collect();
    }
    fn go(&mut self, ctx: &Context, tab: usize) {
        if tab != self.tab {
            self.tab = tab;
            self.since = ctx.input(|i| i.time);
            self.confirm = None;
            if self.rx.is_none() {
                self.choice = None;
            }
            self.refresh();
        }
    }
    fn act(&mut self, id: usize) {
        let (tx, rx) = mpsc::channel();
        self.rx = Some(rx);
        let (stop, stopped) = mpsc::channel();
        self.stop = (id < 2).then_some(stop);
        let (game, c) = (self.game.clone(), self.c.clone());
        let p = self.confirm.take().unwrap_or_default();
        self.mood = Mood::Calm;
        self.msg = match id {
            0 => "Vérification du mod, puis lancement du jeu…",
            1 => "Préparation du jeu sans le mod…",
            2 => "Installation du mod…",
            3 => "Réparation du mod…",
            4 => "Contrôle des fichiers…",
            5 => "Désactivation du mod…",
            6 => "Copie de ta progression…",
            7 => "Restauration de ta progression…",
            _ => "Ouverture du dossier…",
        }
        .into();
        std::thread::spawn(move || {
            let start = || {
                let _ = tx.send(Step::Soon);
                stopped.recv_timeout(WAIT) == Err(mpsc::RecvTimeoutError::Timeout)
            };
            let m = action(game, c, id, p, start).map_err(|e| e.to_string());
            log(&match &m {
                Ok(t) => t.clone(),
                Err(e) => tf("Arrêt : {}", &[&tr(e)]),
            });
            let _ = tx.send(Step::End(m));
        });
    }
    fn select(&mut self) {
        let g = Game {
            dir: P::from(self.path.trim().trim_matches('"')),
            store: self.store,
        };
        let done = g.valid().and_then(|_| {
            put(
                &data().join("jeu.txt"),
                format!("{}\n{}", g.dir.display(), g.store).as_bytes(),
            )
        });
        match done {
            Ok(_) => {
                self.c = initial(&g);
                self.applied = self.c.clone();
                self.game = g;
                self.msg = tf("Jeu {} sélectionné.", &[&STORES[self.store]]);
                self.mood = Mood::Good;
                self.refresh();
            }
            Err(e) => {
                self.msg = e.to_string();
                self.mood = Mood::Bad;
            }
        }
    }
    /// Ligne d'action : son effet s'affiche en bas pendant le survol.
    fn run(
        &mut self,
        u: &mut Ui,
        t: &str,
        h: f32,
        main: bool,
        id: usize,
        hint: &'static str,
    ) -> bool {
        let s = item(u, t, End::Nothing, h, main).0;
        let over = self.tell(&s, hint);
        if s.clicked() {
            self.act(id);
        }
        over
    }
    fn tell(&mut self, s: &Response, hint: &'static str) -> bool {
        let over = s.hovered() || s.has_focus();
        if over {
            self.hint = hint;
        }
        over
    }
    fn nav(&mut self, u: &mut Ui, full: Rect) {
        let r = Rect::from_min_size(
            full.min + vec2(EDGE - 24., 24.),
            vec2(full.width() - 2. * EDGE, 40.),
        );
        u.allocate_new_ui(UiBuilder::new().max_rect(r), |u| {
            u.horizontal(|u| {
                u.spacing_mut().item_spacing.x = 4.;
                let red = self.tab == 0;
                for (i, t) in TABS.into_iter().map(tr).enumerate() {
                    let on = self.tab == i;
                    let g = u
                        .painter()
                        .layout_no_wrap(t.into(), head(25.), Color32::WHITE);
                    let (r, s) = u.allocate_exact_size(vec2(g.size().x + 26., 36.), Sense::click());
                    s.widget_info(|| {
                        WidgetInfo::selected(WidgetType::SelectableLabel, true, on, t)
                    });
                    // Noir sur le ciel rouge, blanc pour la page ouverte : le menu pause du jeu.
                    let c = match (on || s.hovered(), red) {
                        (true, _) => Color32::WHITE,
                        (_, true) => INK,
                        _ => ASH,
                    };
                    let at = r.center() - g.size() / 2.;
                    u.painter().galley_with_override_text_color(at, g, c);
                    if on && !red {
                        outline(u.painter(), r.shrink2(vec2(2., 1.)), HOT);
                    }
                    ring(u, r, &s);
                    if s.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                        self.go(&u.ctx().clone(), i);
                    }
                }
            });
        });
    }
    fn language(&mut self, u: &mut Ui, full: Rect) {
        for (i, (t, name)) in [("FR", "Français"), ("EN", "English")]
            .into_iter()
            .enumerate()
        {
            let at = pos2(full.right() - 106. + 46. * i as f32, full.top() + 42.);
            let r = Rect::from_min_size(at, vec2(46., 32.));
            let s = u.interact(r, Id::new(t), Sense::click());
            let on = lang::english() == (i == 1);
            s.widget_info(|| WidgetInfo::selected(WidgetType::RadioButton, true, on, name));
            let p = u.painter();
            p.rect_filled(r, 0., Color32::from_black_alpha(if on { 235 } else { 150 }));
            let c = if on || s.hovered() {
                Color32::WHITE
            } else {
                ASH
            };
            p.text(r.center(), Align2::CENTER_CENTER, t, head(20.), c);
            if on {
                outline(p, r.shrink(1.5), HOT);
            }
            ring(u, r, &s);
            let s = s.on_hover_cursor(CursorIcon::PointingHand);
            if s.clicked() && !on {
                if let Err(e) = lang::save(i == 1) {
                    self.msg = e.to_string();
                    self.mood = Mood::Bad;
                }
                self.refresh();
            }
        }
    }
    fn footer(&mut self, u: &mut Ui, r: Rect) {
        let p = u.painter().clone();
        p.rect_filled(r, 0., Color32::from_black_alpha(235));
        let busy = self.rx.is_some();
        let x = r.left() + EDGE;
        let c = pos2(x + 6., r.center().y);
        if busy {
            let t = u.input(|i| i.time) as f32;
            let w = r.width() * 0.28;
            let at = if still() { 0.3 } else { (t * 0.55).fract() };
            let l = r.left() - w + (r.width() + w) * at;
            let bar = Rect::from_min_size(pos2(l, r.top()), vec2(w, 3.)).intersect(r);
            p.rect_filled(bar, 0., HOT);
            u.ctx().request_repaint();
        }
        match self.mood {
            _ if busy => {
                p.circle_filled(c, 4.5, SUN);
            }
            Mood::Calm => {
                p.circle_filled(c, 4., if self.ready { BONE } else { ASH });
            }
            Mood::Good => tick(&p, c, Color32::WHITE),
            Mood::Bad => cross(&p, c, HOT),
        }
        let msg = if self.hint.is_empty() || busy {
            tr(&self.msg)
        } else {
            tr(self.hint)
        };
        let n = p.layout_no_wrap(
            tf("Launcher {}, mod {} non officiel", &[&maj::VERSION, &MOD]),
            text(15.),
            ASH,
        );
        let nx = r.right() - EDGE - n.size().x;
        p.galley(pos2(nx, r.center().y - n.size().y / 2.), n, ASH);
        let g = p.layout(msg.to_string(), text(18.), BONE, nx - x - 50.);
        p.galley(pos2(x + 22., r.center().y - g.size().y / 2.), g, BONE);
    }
    fn home(&mut self, u: &mut Ui, full: Rect, foot: Rect) {
        const W: f32 = 384.;
        let k = self.kit.clone();
        let back = Rect::from_min_size(
            full.min + vec2(EDGE - 26., 74.),
            vec2(W + 52., (foot.top() - full.top() - 86.).min(512.)),
        );
        u.painter()
            .image(k.panel.id(), back, whole(), Color32::from_black_alpha(238));
        let left = Rect::from_min_size(back.min + vec2(26., 20.), vec2(W, back.height() - 28.));
        let mut rows = [Rect::NOTHING; 2];
        u.allocate_new_ui(UiBuilder::new().max_rect(left), |u| {
            let free = self.rx.is_none();
            if !free {
                u.disable();
            }
            let tall = ((W - 28.) / k.coop.aspect_ratio()).min(156.);
            let size = vec2(W, tall + 8.);
            let (r, _) = u.allocate_exact_size(size, Sense::hover());
            let id = Id::new("titre");
            let a = u.ctx().animate_bool_with_time(id, self.online, quick(0.18));
            let logo = Rect::from_center_size(r.center(), vec2(tall * k.coop.aspect_ratio(), tall));
            u.painter()
                .image(k.coop.id(), logo, whole(), Color32::WHITE);
            if a > 0. {
                u.painter().image(k.online.id(), logo, whole(), fade(a));
            }
            rule(u);
            let (coop, _) = item(u, "RED DEAD COOP HISTOIRE", End::Nothing, 58., free);
            self.tell(&coop, "Jouer l’histoire à deux, avec le mod.");
            let (online, _) = item(u, "RED DEAD ONLINE", End::Nothing, 50., false);
            let over = self.tell(&online, "Jouer en ligne, sans le mod.");
            self.online = self.choice.unwrap_or(over);
            rows = [coop.rect, online.rect];
            for (i, s) in [coop, online].into_iter().enumerate() {
                let (me, at) = (Some(i == 1), s.rect.right_center() - vec2(PAD + 6., 0.));
                let on = self.choice == me;
                chevron(u.painter(), at, 1., if on { HOT } else { BONE });
                if s.clicked() && !twice(u) {
                    self.choice = if on { None } else { me };
                }
            }
            let role = if self.c.host { "Hébergeur" } else { "Invité" };
            let (s, n) = item(u, "Rôle", End::Pick(role), 40., false);
            self.tell(
                &s,
                "L’hébergeur ouvre la partie avec son histoire. L’invité le rejoint avec un code.",
            );
            if n != 0 {
                self.c.host = !self.c.host;
            }
            field(u, "Pseudo", &mut self.c.name, 210., 24);
            self.shop(u);
            let state = match self.state() {
                Mod::None => "Non installé",
                Mod::Off => "Désactivé",
                Mod::Dated => "À mettre à jour",
                Mod::On => "Activé",
            };
            let (s, _) = item(u, "Mod coop", End::Text(state), 40., false);
            self.tell(&s, "Installer, réparer, vérifier ou désactiver le mod.");
            if s.clicked() {
                self.go(&u.ctx().clone(), 1);
            }
            close(u, "");
        });
        let top = (full.top() + full.height() * 0.6).max(full.top() + 400.);
        if let Some(online) = self.choice {
            self.choose(
                u,
                online,
                pos2(back.right() + 6., rows[online as usize].top()),
                top,
            );
        }
        let right = Rect::from_min_max(
            pos2(back.right() + 44., top),
            pos2(full.right() - EDGE, foot.top()),
        );
        u.allocate_new_ui(UiBuilder::new().max_rect(right), |u| {
            u.spacing_mut().item_spacing.y = 7.;
            let (t, steps) = if self.c.host {
                (
                    "TU HÉBERGES LA PARTIE",
                    [
                        "Lance Coop, puis charge ta sauvegarde Histoire.",
                        "Appuie deux fois sur F10, ouvre Session, puis Copy my join code.",
                        "Envoie ce code à ton ami, en privé.",
                    ],
                )
            } else {
                (
                    "TU REJOINS TON AMI",
                    [
                        "Lance Coop, puis charge une sauvegarde Histoire.",
                        "Copie le code envoyé par ton ami.",
                        "Appuie deux fois sur F10, ouvre Session, puis Join with the code I copied.",
                    ],
                )
            };
            u.label(RichText::new(tr(t)).font(head(30.)).color(Color32::WHITE));
            u.add_space(4.);
            for (i, t) in steps.into_iter().enumerate() {
                step(u, i, t);
            }
            if self.ready && self.c != self.applied {
                let t = "Tes changements s’appliqueront au prochain lancement de Coop.";
                say(u, t, 17., SUN);
            }
        });
    }
    /// Suit la mise à jour du launcher. Il ne redémarre que si rien n'est en cours ni modifié.
    fn renew(&mut self, ctx: &Context) {
        let Some(n) = self.news.as_ref().and_then(|r| r.try_recv().ok()) else {
            return;
        };
        let free = self.rx.is_none();
        let (mood, msg) = match n {
            maj::News::Done => (
                Mood::Good,
                tf("Launcher mis à jour : version {}.", &[&maj::VERSION]),
            ),
            maj::News::Loading(v) => (Mood::Calm, tf("Mise à jour {} : téléchargement…", &[&v])),
            maj::News::Ready(v) => {
                let quiet = free && self.choice.is_none() && self.c == self.applied;
                if quiet && maj::restart().is_ok() {
                    ctx.send_viewport_cmd(ViewportCommand::Close);
                }
                let t = "Version {} installée. Elle s’ouvrira au prochain démarrage.";
                (Mood::Good, tf(t, &[&v]))
            }
            maj::News::Blocked(v) => (
                Mood::Bad,
                tf(
                    "Mise à jour {} impossible. Télécharge-la sur GitHub.",
                    &[&v],
                ),
            ),
        };
        if free {
            (self.mood, self.msg) = (mood, msg);
        }
    }
    fn state(&self) -> Mod {
        match (self.ready, self.dated, self.known) {
            (true, true, _) => Mod::Dated,
            (true, ..) => Mod::On,
            (_, _, true) => Mod::Off,
            _ => Mod::None,
        }
    }
    /// Secondes restantes avant le lancement.
    fn left(&self) -> Option<f32> {
        let t = self.soon?.saturating_duration_since(Instant::now());
        Some(t.as_secs_f32().ceil())
    }
    /// Panneau à droite du bouton cliqué : avec ou sans lancement, puis de quoi annuler.
    /// Il reste au-dessus de `low`, où commencent les consignes.
    fn choose(&mut self, u: &mut Ui, online: bool, at: Pos2, low: f32) {
        let wait = self.rx.is_some();
        if wait && self.stop.is_none() {
            return;
        }
        let one = wait
            || match self.state() {
                Mod::On => !online,
                Mod::Dated => false,
                _ => online,
            };
        let tall = if one { 72. } else { 120. };
        let at = pos2(at.x, at.y.min(low - tall - 8.));
        let back = Rect::from_min_size(at, vec2(390., tall));
        let k = self.kit.panel.id();
        u.painter()
            .image(k, back, whole(), Color32::from_black_alpha(246));
        let inside = UiBuilder::new().max_rect(back.shrink(14.));
        u.allocate_new_ui(inside, |u| self.options(u, online, wait));
    }
    fn options(&mut self, u: &mut Ui, online: bool, wait: bool) {
        // Le second clic d'un double-clic ne doit rien valider ni annuler.
        let twice = twice(u);
        if wait {
            let left = self.left().map_or(String::new(), |n| format!("{n} s"));
            let s = item(u, "Annuler le lancement", End::Text(&left), 44., true).0;
            if s.clicked() && !twice {
                self.stop = None;
                self.soon = None;
                self.msg = "Annulation du lancement…".into();
            }
            return;
        }
        let only = "Change seulement le mod. Le jeu reste fermé.";
        let play = "Tes réglages sont appliqués, puis le jeu se lance.";
        let bare = "Le jeu se lance sans le mod. Tes réglages sont conservés.";
        let rows: &[_] = match (online, self.state()) {
            (true, Mod::On | Mod::Dated) => &[
                ("Désactiver le mod et lancer le jeu", 1, bare),
                ("Désactiver le mod seulement", 5, only),
            ],
            (true, _) => &[("Lancer le jeu", 1, bare)],
            (_, Mod::On) => &[("Lancer le jeu", 0, play)],
            (_, Mod::Dated) => &[
                ("Mettre à jour le mod et lancer le jeu", 0, play),
                ("Mettre à jour le mod seulement", 2, only),
            ],
            (_, Mod::Off) => &[
                ("Activer le mod et lancer le jeu", 0, play),
                ("Activer le mod seulement", 2, only),
            ],
            (_, Mod::None) => &[
                ("Installer le mod et lancer le jeu", 0, play),
                ("Installer le mod seulement", 2, only),
            ],
        };
        for &(t, id, hint) in rows {
            let s = item(u, t, End::Nothing, 44., false).0;
            self.tell(&s, hint);
            if s.clicked() && !twice {
                self.act(id);
            }
        }
    }
    /// Passe d'une installation trouvée à l'autre, ou ouvre la page Installation.
    fn shop(&mut self, u: &mut Ui) {
        let many = self.found.len() > 1;
        let name = STORES[self.game.store];
        let end = if many {
            End::Pick(name)
        } else {
            End::Text(name)
        };
        let (s, n) = item(u, "Version du jeu", end, 40., false);
        self.tell(&s, "La boutique où le jeu a été acheté.");
        if many && n != 0 {
            let at = self
                .found
                .iter()
                .position(|(p, i)| *p == self.game.dir && *i == self.game.store)
                .unwrap_or(0);
            self.pick((at as i32 + n).rem_euclid(self.found.len() as i32) as usize);
        } else if !many && s.clicked() {
            self.go(&u.ctx().clone(), 1);
        }
    }
    fn pick(&mut self, n: usize) {
        let (p, i) = self.found[n].clone();
        self.path = p.display().to_string();
        self.store = i;
        self.select();
    }
    fn setup(&mut self, u: &mut Ui) {
        section(u, "Jeu détecté");
        if self.found.is_empty() {
            say(
                u,
                "Aucun jeu trouvé sur Steam, Epic Games ou Rockstar. Indique son dossier ci-dessous.",
                18.,
                BONE,
            );
        }
        for (n, (p, i)) in self.found.clone().into_iter().enumerate() {
            let on = p == self.game.dir && i == self.game.store;
            let path = p.display().to_string();
            let (s, _) = item(u, STORES[i], End::Mark(&path, on), 40., false);
            self.tell(&s, "Utiliser cette installation du jeu.");
            if s.clicked() && !on {
                self.pick(n);
            }
        }
        section(u, "Autre dossier");
        let w = u.available_width() - 130.;
        field(u, "Dossier", &mut self.path, w, 260);
        let (s, n) = item(u, "Boutique", End::Pick(STORES[self.store]), 40., false);
        self.tell(&s, "La boutique où le jeu a été acheté.");
        self.store = (self.store as i32 + n).rem_euclid(3) as usize;
        let (s, _) = item(u, "Utiliser ce dossier", End::Nothing, 40., false);
        self.tell(&s, "Le dossier doit contenir RDR2.exe.");
        if s.clicked() {
            self.select();
        }
        section(u, "Mod coop");
        let first = match self.state() {
            Mod::None => "Installer",
            Mod::Off => "Activer",
            Mod::Dated => "Mettre à jour",
            Mod::On => "Réinstaller",
        };
        for (t, main, id, hint) in [
            (
                first,
                true,
                2,
                "Copie ta progression, installe le mod et applique tes réglages.",
            ),
            (
                "Réparer",
                false,
                3,
                "Remet les fichiers du mod manquants ou modifiés, après une copie de sécurité.",
            ),
            (
                "Vérifier",
                false,
                4,
                "Contrôle chaque fichier du mod sans rien modifier.",
            ),
            (
                "Désactiver",
                false,
                5,
                "Enlève le mod du jeu. Tes réglages et tes sauvegardes restent.",
            ),
        ] {
            self.run(u, t, 40., main, id, hint);
        }
        u.add_space(6.);
        say(
            u,
            "Le jeu doit être fermé. La première fois, il faut une sauvegarde Histoire et une connexion Internet : ScriptHook est téléchargé depuis son site officiel, dev-c.com, puis contrôlé.",
            17.,
            ASH,
        );
        u.add_space(12.);
    }
    fn settings(&mut self, u: &mut Ui) {
        section(u, "Connexion");
        let at = PROFILES.iter().position(|p| p.1 == self.c.smooth);
        let name = at.map_or("Personnalisé", |i| PROFILES[i].0);
        let (s, n) = item(u, "Profil", End::Pick(name), 40., false);
        self.tell(
            &s,
            "Longue distance réduit les saccades quand vous habitez loin.",
        );
        if n != 0 {
            self.c.smooth = PROFILES[at.map_or(0, |i| 1 - i)].1;
        }
        slider(u, "Lissage", &mut self.c.smooth, 50..=150, " ms");
        slider(u, "Positions par seconde", &mut self.c.send, 15..=60, "");
        slider(u, "Monde par seconde", &mut self.c.world, 10..=30, "");
        for (t, list) in [
            ("Missions", STORY.as_slice()),
            ("Monde partagé", &WORLD),
            ("À l’essai", &TRIAL),
        ] {
            section(u, t);
            for (i, h) in list {
                let (s, _) = item(u, OPT[*i].1, End::Check(self.c.opts[*i]), 40., false);
                self.tell(&s, h);
                if s.clicked() {
                    self.c.opts[*i] = !self.c.opts[*i];
                }
            }
        }
        section(u, "Touches en jeu");
        for (i, n) in KEY_NAMES.into_iter().enumerate() {
            field(u, n, &mut self.c.keys[i], 110., 12);
        }
        u.add_space(12.);
    }
    fn progress(&mut self, u: &mut Ui) {
        u.add_space(14.);
        self.run(
            u,
            "Copier ma progression",
            40.,
            true,
            6,
            "Copie et vérifie tous tes fichiers de sauvegarde Histoire.",
        );
        self.run(
            u,
            "Ouvrir le dossier des copies",
            40.,
            false,
            8,
            "Affiche les copies dans l’Explorateur.",
        );
        section(u, "Copies disponibles");
        if self.copies.is_empty() {
            say(
                u,
                "Aucune copie pour l’instant. Une copie est faite avant chaque installation.",
                18.,
                ASH,
            );
        }
        for (p, t, n) in self.copies.clone() {
            let open = self.confirm.as_ref() == Some(&p);
            let files = tf(if n > 1 { "{} fichiers" } else { "{} fichier" }, &[&n]);
            let (s, _) = item(u, &t, End::Text(&files), 40., false);
            self.tell(&s, "Restaurer cette copie. Une confirmation sera demandée.");
            if s.clicked() {
                self.confirm = (!open).then(|| p.clone());
            }
            if open {
                u.add_space(6.);
                say(
                    u,
                    "Remplacer ta progression actuelle par cette copie ? L’état actuel sera copié avant.",
                    18.,
                    SUN,
                );
                u.columns(2, |c| {
                    self.run(
                        &mut c[0],
                        "Remplacer",
                        40.,
                        true,
                        7,
                        "Ferme le jeu et vérifie la synchronisation cloud avant de restaurer.",
                    );
                    let s = item(&mut c[1], "Annuler", End::Nothing, 40., false).0;
                    if s.clicked() {
                        self.confirm = None;
                    }
                });
                u.add_space(8.);
            }
        }
    }
    fn health(&mut self, u: &mut Ui) {
        section(u, "État");
        let hook = data().join("ScriptHook.zip").is_file();
        for (ok, t) in [
            (self.game.valid().is_ok(), "Jeu trouvé"),
            (self.ready, "Mod activé"),
            (self.game.saved().is_file(), "Réglages enregistrés"),
            (hook, "ScriptHook téléchargé"),
            (!self.copies.is_empty(), "Progression copiée"),
        ] {
            info(u, t, "", Some(ok));
        }
        section(u, "Outils");
        self.run(
            u,
            "Vérifier le mod",
            40.,
            true,
            4,
            "Contrôle chaque fichier du mod sans rien modifier.",
        );
        self.run(
            u,
            "Ouvrir le journal",
            40.,
            false,
            9,
            "Affiche le journal et le code source du mod dans l’Explorateur.",
        );
        section(u, "Dernières opérations");
        if self.journal.is_empty() {
            say(u, "Rien à signaler pour l’instant.", 18., ASH);
        }
        for (t, m) in &self.journal {
            u.horizontal_top(|u| {
                let (r, _) = u.allocate_exact_size(vec2(100., 20.), Sense::hover());
                u.painter()
                    .text(r.left_center(), Align2::LEFT_CENTER, t, text(16.), ASH);
                say(u, m, 16., BONE);
            });
        }
        u.add_space(12.);
    }
    fn guide(&mut self, u: &mut Ui) {
        for (t, steps) in [
            (
                "Avant de partir",
                [
                    "Installez la même version du launcher sur les deux PC.",
                    "Choisissez un hébergeur, un invité et deux pseudos différents.",
                    "Ayez chacun une sauvegarde Histoire, de préférence au chapitre 2 ou après.",
                ],
            ),
            (
                "Se retrouver",
                [
                    "Les deux joueurs lancent Red Dead Coop histoire et chargent leur sauvegarde.",
                    "L’hébergeur appuie deux fois sur F10, ouvre Session, puis Copy my join code.",
                    "L’invité copie ce code, appuie deux fois sur F10, puis choisit Join with the code I copied.",
                ],
            ),
        ] {
            section(u, t);
            for (i, s) in steps.into_iter().enumerate() {
                step(u, i, s);
                u.add_space(3.);
            }
        }
        section(u, "Touches en jeu");
        info(u, "Menu Coop", "F10 deux fois", None);
        info(u, "Statut de la partie", "F10", None);
        info(u, "Rejoindre ou observer", "F9", None);
        info(u, "Réanimer", "F7", None);
        for (i, n) in KEY_NAMES.into_iter().enumerate() {
            info(u, n, &self.applied.keys[i], None);
        }
        section(u, "À savoir");
        u.spacing_mut().item_spacing.y = 9.;
        for t in [
            "Les missions suivent l’histoire de l’hébergeur. Ferme le jeu avant de changer de rôle.",
            "Pour jouer en ligne, passe toujours par Red Dead Online dans ce launcher : le mod est désactivé avant le lancement.",
            "Le launcher cherche sa mise à jour sur GitHub à chaque ouverture. Elle contient aussi la dernière version du mod.",
            "La partie n’est pas publiée. L’ouverture de ports, l’envoi de journaux et les mises à jour automatiques du mod sont désactivés.",
            "Application et mod non officiels, sans lien avec Rockstar Games. Mod : BigCheeseThe3st/rdr2-coop, licence GPL v3. ScriptHook : Alexander Blade. Polices : Kelly Slab et Rokkitt, licence OFL. Des antivirus ont signalé le chargeur du mod.",
        ] {
            say(u, t, 17., ASH);
        }
        u.add_space(12.);
    }
}
impl eframe::App for App {
    fn update(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        self.show(ctx);
    }
}
impl App {
    fn show(&mut self, ctx: &Context) {
        if let Some(rx) = &self.rx {
            let end = match rx.try_recv() {
                Ok(Step::End(r)) => Some(r),
                Ok(Step::Soon) => {
                    self.soon = self.stop.is_some().then(|| Instant::now() + WAIT);
                    None
                }
                Err(mpsc::TryRecvError::Disconnected) => Some(Err(
                    "Opération interrompue. Ouvre Diagnostic pour le détail.".into(),
                )),
                _ => None,
            };
            if let Some(r) = end {
                self.rx = None;
                self.stop = None;
                self.soon = None;
                self.choice = None;
                self.mood = if r.is_ok() { Mood::Good } else { Mood::Bad };
                self.msg = r.unwrap_or_else(|e| e);
                self.refresh();
            }
        }
        self.renew(ctx);
        if let Some(n) = self.left() {
            self.msg = tf("Lancement du jeu dans {} s…", &[&n]);
        }
        self.hint = "";
        // Pendant l'attente, la ligne active est celle qui annule.
        let wait = self.tab == 0 && self.stop.is_some();
        let menu = if wait { TABS.len() } else { self.tab };
        Rank::begin(ctx, menu);
        ctx.data_mut(|d| d.insert_temp(Id::new("ligne"), self.kit.row.id()));
        CentralPanel::default()
            .frame(Frame::new().fill(INK))
            .show(ctx, |u| {
                let full = ctx.screen_rect();
                let k = self.kit.clone();
                let a = ctx.animate_bool_with_time(Id::new("fond"), self.tab != 0, quick(0.25));
                if a < 1. {
                    cover(u.painter(), full, &k.home, 1.);
                }
                if a > 0. {
                    cover(u.painter(), full, &k.page, a);
                }
                chrome(u, full);
                self.nav(u, full);
                self.language(u, full);
                let foot = Rect::from_min_max(pos2(full.left(), full.bottom() - 52.), full.max);
                let t = (u.input(|i| i.time) - self.since) as f32 / 0.28;
                let e = if still() || t >= 1. {
                    1.
                } else {
                    ctx.request_repaint();
                    1. - (1. - t.max(0.)).powi(4)
                };
                let free = self.rx.is_none();
                u.scope(|u| {
                    u.set_opacity(0.35 + 0.65 * e);
                    if !free && (self.tab != 0 || self.stop.is_none()) {
                        u.disable();
                    }
                    if self.tab == 0 {
                        self.home(u, full, foot);
                        return;
                    }
                    let x = full.left() + EDGE - 16. * (1. - e);
                    let w = (full.width() * 0.5).min(700.);
                    let body = Rect::from_min_max(
                        pos2(x, full.top() + 94.),
                        pos2(x + w, foot.top() - 14.),
                    );
                    let ink = Rect::from_min_max(
                        body.min - vec2(26., 20.),
                        pos2(body.right() + 26., foot.top()),
                    );
                    u.painter()
                        .image(k.panel.id(), ink, whole(), Color32::from_black_alpha(242));
                    let edit = self.tab == 2 && (self.c != self.applied || !self.ready);
                    u.allocate_new_ui(UiBuilder::new().max_rect(body), |u| {
                        header(u, TABS[self.tab]);
                        let low = if edit { 86. } else { 34. };
                        ScrollArea::vertical()
                            .id_salt(self.tab)
                            .auto_shrink(false)
                            .max_height(u.available_height() - low)
                            .show(u, |u| {
                                // Marge pour le cadre de la ligne active, puis pour l'ascenseur.
                                Frame::new()
                                    .inner_margin(Margin {
                                        left: 3,
                                        right: 14,
                                        top: 0,
                                        bottom: 0,
                                    })
                                    .show(u, |u| match self.tab {
                                        1 => self.setup(u),
                                        2 => self.settings(u),
                                        3 => self.progress(u),
                                        4 => self.health(u),
                                        _ => self.guide(u),
                                    });
                            });
                        if edit {
                            u.add_space(6.);
                            u.columns(2, |c| {
                                let hint =
                                    "Enregistre ces réglages dans le mod. Le jeu doit être fermé.";
                                self.run(&mut c[0], "Appliquer", 40., true, 2, hint);
                                let s = item(&mut c[1], "Annuler", End::Nothing, 40., false).0;
                                if s.clicked() {
                                    self.c = self.applied.clone();
                                }
                            });
                        }
                        let note = match (self.tab, edit) {
                            (2, true) => "Réglages modifiés",
                            (2, false) => "Tous les réglages sont appliqués",
                            _ => "",
                        };
                        close(u, note);
                    });
                });
                self.footer(u, foot);
            });
    }
}
pub fn run(init_error: Option<String>) -> eframe::Result {
    let icon = eframe::icon_data::from_png_bytes(include_bytes!("../assets/icon.png"))
        .expect("icône intégrée");
    eframe::run_native(
        "RDR2 Coop Launcher",
        eframe::NativeOptions {
            viewport: ViewportBuilder::default()
                .with_inner_size([1160., 720.])
                .with_min_inner_size([1040., 660.])
                .with_decorations(false)
                .with_icon(icon),
            centered: true,
            ..Default::default()
        },
        Box::new(|cc| {
            theme(&cc.egui_ctx);
            #[allow(unused_mut)]
            let mut app = App::new(&cc.egui_ctx, init_error);
            #[cfg(feature = "shot")]
            app.pose();
            let (tx, rx) = mpsc::channel();
            app.news = Some(rx);
            let ctx = cc.egui_ctx.clone();
            std::thread::spawn(move || {
                let _ = maj::look(|n| {
                    let _ = tx.send(n);
                    ctx.request_repaint();
                });
            });
            Ok(Box::new(app))
        }),
    )
}
// États figés pour les captures de contrôle : cargo build --features shot
#[cfg(feature = "shot")]
impl App {
    fn pose(&mut self) {
        let s = env::var("FRONTIER_SHOT").unwrap_or_default();
        lang::set(s.ends_with("-en"));
        let s = s.trim_end_matches("-en");
        self.refresh();
        self.c.name = "Player".into();
        self.applied.name = self.c.name.clone();
        self.tab = s[..1].parse().unwrap_or(0);
        match &s[1..] {
            "occupe" => {
                let (tx, rx) = mpsc::channel();
                std::mem::forget(tx);
                self.rx = Some(rx);
                self.choice = Some(true);
                self.stop = Some(mpsc::channel().0);
                self.soon = Some(Instant::now() + WAIT);
            }
            "coop" | "online" | "eteint" | "ancien" | "jamais" | "eteintonline" => {
                self.choice = Some(s.ends_with("online"));
                self.ready = !s.contains("eteint") && !s.contains("jamais");
                (self.dated, self.known) = (s.contains("ancien"), !s.contains("jamais"));
            }
            "erreur" => {
                self.mood = Mood::Bad;
                self.c.host = true;
                self.msg =
                    "Aucune sauvegarde Histoire trouvée. Crées-en une dans le jeu avant de continuer."
                        .into();
            }
            "modifie" => self.c.smooth = 70,
            "deux" => self.found.push((self.game.dir.clone(), 1)),
            "confirme" => self.confirm = self.copies.first().map(|c| c.0.clone()),
            "vide" => {
                self.found.clear();
                self.copies.clear();
                self.ready = false;
            }
            _ => (),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// État identique sur toutes les machines, avec ou sans le jeu.
    fn sample(ctx: &Context) -> App {
        let mut app = App::new(ctx, None);
        app.tab = 0;
        app.ready = true;
        app.c = Config::read("");
        app.applied = app.c.clone();
        // Dossier absent : un clic de trop dans un test ne peut pas toucher au vrai jeu.
        app.game.dir = P::from("absent");
        app.game.store = 0;
        app.found = vec![(app.game.dir.clone(), 0)];
        app
    }
    fn texts(s: &Shape, out: &mut Vec<String>) {
        match s {
            Shape::Text(t) => out.push(t.galley.text().into()),
            Shape::Vec(v) => v.iter().for_each(|s| texts(s, out)),
            _ => (),
        }
    }
    /// Aucun mot français ne doit rester à l'écran en anglais, sur toute la hauteur des pages.
    #[test]
    fn english() {
        let _alone = ALONE.lock();
        lang::set(true);
        let ctx = Context::default();
        theme(&ctx);
        let mut app = sample(&ctx);
        let mut seen = vec![];
        for pass in 0..4 {
            for tab in 0..6 {
                app.tab = tab;
                app.journal.clear();
                app.copies = vec![(P::from("copie"), stamp("1797703503705", true), 2)];
                app.confirm = (pass > 1).then(|| P::from("copie"));
                app.ready = pass % 2 == 0;
                app.dated = pass == 2;
                app.choice = [None, Some(true), Some(false), None][pass];
                app.c.host = pass > 1;
                app.c.smooth = if pass > 1 { 80 } else { 70 };
                if pass == 3 {
                    app.found.clear();
                    app.copies.clear();
                }
                for _ in 0..3 {
                    let input = RawInput {
                        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1160., 4000.))),
                        ..Default::default()
                    };
                    let out = ctx.run(input, |c| app.show(c));
                    out.shapes.iter().for_each(|s| texts(&s.shape, &mut seen));
                }
            }
        }
        // Le panneau de droite, dans chaque état du mod.
        app.tab = 0;
        for n in 0..8 {
            (app.ready, app.dated, app.known) = (n & 1 > 0, n & 2 > 0, n & 4 > 0);
            for online in [false, true] {
                app.choice = Some(online);
                let out = ctx.run(RawInput::default(), |c| app.show(c));
                out.shapes.iter().for_each(|s| texts(&s.shape, &mut seen));
            }
        }
        lang::set(false);
        assert!(seen.len() > 300);
        let words = [
            "le", "la", "les", "de", "du", "des", "un", "une", "ton", "ta", "tes", "et", "ou",
            "pour", "dans", "est", "sur", "avec", "jeu",
        ];
        for t in seen {
            let french = t.contains(|c| "éèêàùçôîœÉÀ".contains(c))
                || t.to_lowercase()
                    .split(|c: char| !c.is_alphabetic())
                    .any(|w| words.contains(&w));
            assert!(!french, "{t}");
        }
    }
    /// Chaque modèle garde le même nombre de valeurs, et aucune clé n'est en double.
    #[test]
    fn dictionary() {
        for (i, (fr, en)) in lang::TEXT.iter().enumerate() {
            assert_eq!(fr.matches("{}").count(), en.matches("{}").count(), "{fr}");
            assert!(lang::TEXT[..i].iter().all(|(k, _)| k != fr), "{fr}");
        }
    }
    /// Souris et clavier sur l'accueil et les réglages, sans fenêtre ni lancement du jeu.
    #[test]
    fn menu() {
        let _alone = ALONE.lock();
        lang::set(false);
        let ctx = Context::default();
        theme(&ctx);
        // Le choix de langue est écrit : ce test a son propre dossier de données.
        let home = env::temp_dir().join(format!("frontier-{}", now()));
        fs::create_dir_all(home.join("FrontierCoop")).unwrap();
        env::set_var("LOCALAPPDATA", &home);
        let mut app = sample(&ctx);
        let mut time = 0.;
        let mut play = |app: &mut App, events: Vec<Event>| {
            for events in events.into_iter().map(|e| vec![e]).chain([vec![], vec![]]) {
                time += 0.1;
                let input = RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1160., 720.))),
                    time: Some(time),
                    events,
                    ..Default::default()
                };
                let _ = ctx.run(input, |c| app.show(c));
            }
            Rank::with(&ctx, |k| (k.at, k.n))
        };
        let click = |x: f32, y: f32| {
            let pos = pos2(x, y);
            let press = |pressed| Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            };
            vec![Event::PointerMoved(pos), press(true), press(false)]
        };
        let key = |key| {
            vec![Event::Key {
                key,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::NONE,
            }]
        };
        assert_eq!(play(&mut app, vec![]), (1, 6));
        // Le survol déplace le cadre et change le titre.
        let over = vec![Event::PointerMoved(pos2(200., 343.))];
        assert_eq!(play(&mut app, over), (2, 6));
        assert!(app.online);
        // Chaque chevron change le rôle.
        let host = app.c.host;
        assert_eq!(play(&mut app, click(418., 393.)), (3, 6));
        assert_eq!(app.c.host, !host);
        play(&mut app, click(337., 393.));
        assert_eq!(app.c.host, host);
        // Les flèches suivent les lignes, champ de texte compris.
        for at in [4, 5, 6] {
            assert_eq!(play(&mut app, key(Key::ArrowDown)), (at, 6));
        }
        for at in [5, 4, 3] {
            assert_eq!(play(&mut app, key(Key::ArrowUp)), (at, 6));
        }
        play(&mut app, key(Key::ArrowRight));
        assert_eq!(app.c.host, !host);
        play(&mut app, key(Key::ArrowLeft));
        assert_eq!(app.c.host, host);
        // Chaque mode ouvre ses deux choix à droite, sans quitter le menu ; recliquer les ferme.
        // Mod activé : Coop n'a plus qu'à lancer le jeu. Sinon, c'est Online.
        for (y, online, ready) in [
            (285., false, true),
            (343., true, true),
            (285., false, false),
            (343., true, false),
        ] {
            app.ready = ready;
            let rows = if online == ready { 8 } else { 7 };
            assert_eq!(play(&mut app, click(200., y)).1, rows);
            assert_eq!(app.choice, Some(online));
            play(&mut app, vec![]);
            play(&mut app, click(200., y));
            assert_eq!(app.choice, None);
            play(&mut app, vec![]);
        }
        // Le dossier de test est absent : le choix de droite est bien pris, puis refusé.
        play(&mut app, click(200., 285.));
        play(&mut app, click(600., 355.));
        assert!(app.msg.starts_with("Installation du mod"), "{}", app.msg);
        while app.rx.is_some() {
            play(&mut app, vec![]);
        }
        assert!(app.mood == Mood::Bad && app.choice.is_none());
        // Pendant l'attente, le panneau de droite annule le lancement.
        let (stop, stopped) = mpsc::channel();
        let (end, rx) = mpsc::channel();
        (app.choice, app.stop, app.rx) = (Some(true), Some(stop), Some(rx));
        end.send(Step::Soon).unwrap();
        assert_eq!(play(&mut app, vec![]), (7, 7));
        assert_eq!(app.msg, "Lancement du jeu dans 5 s…");
        play(&mut app, click(600., 355.));
        assert_eq!(stopped.try_recv(), Err(mpsc::TryRecvError::Disconnected));
        end.send(Step::End(Ok(
            "Lancement annulé. Le mod est désactivé.".into()
        )))
        .unwrap();
        assert_eq!(play(&mut app, vec![]), (1, 6));
        assert!(app.rx.is_none() && app.choice.is_none());
        // Réglages : une case change, puis Annuler remet la valeur enregistrée.
        play(&mut app, click(308., 41.));
        assert_eq!(app.tab, 2);
        play(&mut app, vec![]);
        let was = app.c.opts[STORY[0].0];
        play(&mut app, click(300., 502.));
        assert_eq!(app.c.opts[STORY[0].0], !was);
        play(&mut app, click(450., 598.));
        assert!(app.c == app.applied);
        // La langue change tout de suite et reste mémorisée.
        for (x, en) in [(1123., true), (1077., false)] {
            play(&mut app, click(x, 58.));
            assert_eq!(lang::english(), en);
            lang::set(!en);
            lang::load();
            assert_eq!(lang::english(), en);
        }
        fs::remove_dir_all(home).unwrap();
    }
}
