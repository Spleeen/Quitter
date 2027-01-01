// Quitter - dessin Win32 en mémoire, thèmes et dimensions logiques 96 ppp.
// Révision : 01/01/2027. Usage : module interne de Quitter.
use super::*;
use ui::{FIELD_Y, FOOTER, Hit, Page};
#[derive(Clone, Copy)]
pub struct Palette {
    pub bg: u32,
    pub surface: u32,
    pub head: u32,
    pub edge: u32,
    pub fg: u32,
    pub sub: u32,
    pub hover: u32,
    pub pressed: u32,
    pub accent: u32,
    pub inverse: u32,
    pub blue: u32,
}
pub fn rgb(c: u32) -> u32 {
    ((c & 255) << 16) | (c & 0xff00) | ((c >> 16) & 255)
}
pub fn palette(dark: bool) -> Palette {
    let [
        bg,
        surface,
        head,
        edge,
        fg,
        sub,
        hover,
        pressed,
        accent,
        inverse,
        blue,
    ] = if dark {
        [
            0x191d23, 0x222831, 0x2b323d, 0x465260, 0xf2f6fc, 0xbecbdc, 0x354457, 0x405878,
            0x75cbff, 0x102035, 0x60cdff,
        ]
    } else {
        [
            0xf2f5f9, 0xffffff, 0xe7edf5, 0xc5cfdd, 0x142238, 0x465974, 0xdceafa, 0xc3defb,
            0x005fb4, 0xffffff, 0x0067c0,
        ]
    };
    Palette {
        bg,
        surface,
        head,
        edge,
        fg,
        sub,
        hover,
        pressed,
        accent,
        inverse,
        blue,
    }
}
pub unsafe fn font(dpi: i32, height: i32, bold: bool, icons: bool) -> HFONT {
    CreateFontW(
        -((height * dpi + 48) / 96),
        0,
        0,
        0,
        if bold { 600 } else { 400 },
        0,
        0,
        0,
        DEFAULT_CHARSET as u32,
        0,
        0,
        CLEARTYPE_NATURAL_QUALITY as u32,
        0,
        wide(if icons {
            "Segoe Fluent Icons"
        } else if bold {
            "Segoe UI Semibold"
        } else {
            "Segoe UI"
        })
        .as_ptr(),
    )
}
struct Canvas {
    dc: HDC,
    d: i32,
    p: Palette,
    fonts: [HFONT; 8],
}
impl Drop for Canvas {
    fn drop(&mut self) {
        unsafe {
            for f in self.fonts {
                DeleteObject(f);
            }
        }
    }
}
impl Canvas {
    fn n(&self, x: i32) -> i32 {
        (x * self.d + 48) / 96
    }
    fn rect(&self, x: i32, y: i32, w: i32, h: i32) -> RECT {
        RECT {
            left: self.n(x),
            top: self.n(y),
            right: self.n(x + w),
            bottom: self.n(y + h),
        }
    }
    unsafe fn fill(&self, x: i32, y: i32, w: i32, h: i32, c: u32) {
        let b = CreateSolidBrush(rgb(c));
        FillRect(self.dc, &self.rect(x, y, w, h), b);
        DeleteObject(b);
    }
    unsafe fn rounded(&self, x: i32, y: i32, w: i32, h: i32, c: u32, edge: u32) {
        let mut r = self.rect(x, y, w, h);
        r.top += self.n(1) / 2;
        r.left += self.n(1) / 2;
        let b = CreateSolidBrush(rgb(c));
        let p = CreatePen(PS_SOLID, self.n(1), rgb(edge));
        let ob = SelectObject(self.dc, b);
        let op = SelectObject(self.dc, p);
        RoundRect(
            self.dc,
            r.left,
            r.top,
            r.right,
            r.bottom,
            self.n(8),
            self.n(8),
        );
        SelectObject(self.dc, op);
        SelectObject(self.dc, ob);
        DeleteObject(b);
        DeleteObject(p);
    }
    unsafe fn label(&self, x: i32, y: i32, w: i32, h: i32, s: &str, f: usize, c: u32, format: u32) {
        if w <= 0 {
            return;
        }
        let mut r = self.rect(x, y, w, h);
        if f == 2 {
            r.top += self.n(1) / 2;
            r.bottom += self.n(1) / 2;
        }
        let old = SelectObject(self.dc, self.fonts[f]);
        SetTextColor(self.dc, rgb(c));
        let mut t = wide(s);
        // GDI rounds every advance at the chosen DPI. Measure at 16x and round only
        // the cumulative positions, as in the DirectWrite layout used in Qt.
        if f < 3
            && s.chars()
                .all(|c| c.is_ascii() || matches!(c, '\u{00a0}'..='\u{017f}' | '\u{2019}'))
            && !s.is_empty()
            && s.len() < 256
        {
            let n = t.len() - 1;
            let mut size = SIZE::default();
            let mut widths = [0; 256];
            SelectObject(self.dc, self.fonts[f + 5]);
            let measured = GetTextExtentExPointW(
                self.dc,
                t.as_ptr(),
                n as i32,
                i32::MAX,
                null_mut(),
                widths.as_mut_ptr(),
                &mut size,
            ) != 0;
            SelectObject(self.dc, self.fonts[f]);
            let span = (size.cx + 8) / 16;
            if measured && span <= r.right - r.left {
                let mut prior = 0;
                for value in &mut widths[..n] {
                    let next = (*value + 8) / 16;
                    *value = next - prior;
                    prior = next
                }
                let mut metrics = TEXTMETRICW::default();
                GetTextMetricsW(self.dc, &mut metrics);
                let x = if format == DT_RIGHT {
                    r.right - span
                } else if format == DT_CENTER {
                    r.left + (r.right - r.left - span) / 2
                } else {
                    r.left
                };
                let y = r.top + (r.bottom - r.top - metrics.tmHeight) / 2;
                if ExtTextOutW(
                    self.dc,
                    x,
                    y,
                    ETO_CLIPPED,
                    &r,
                    t.as_ptr(),
                    n as u32,
                    widths.as_ptr(),
                ) != 0
                {
                    SelectObject(self.dc, old);
                    return;
                }
            }
        }
        DrawTextW(
            self.dc,
            t.as_mut_ptr(),
            -1,
            &mut r,
            format | DT_NOPREFIX | DT_SINGLELINE | DT_END_ELLIPSIS | DT_VCENTER,
        );
        SelectObject(self.dc, old);
    }
    unsafe fn glyph(&self, x: i32, y: i32, code: u32, c: u32, small: bool) {
        self.label(
            x - 12,
            y - 12,
            24,
            24,
            &char::from_u32(code).unwrap_or_default().to_string(),
            if small { 4 } else { 3 },
            c,
            DT_CENTER,
        )
    }
    unsafe fn button(&self, x: i32, y: i32, w: i32, label: &str, primary: bool, hover: bool) {
        let p = self.p;
        self.rounded(
            x,
            y,
            w,
            32,
            if primary && hover {
                if p.inverse == 0xffffff {
                    0x004689
                } else {
                    0x9dddff
                }
            } else if primary {
                p.accent
            } else if hover {
                p.hover
            } else {
                p.surface
            },
            if primary || hover { p.accent } else { p.edge },
        );
        self.label(
            x + 2,
            y,
            w - 4,
            32,
            label,
            0,
            if primary { p.inverse } else { p.fg },
            DT_CENTER,
        )
    }
    unsafe fn icon(&self, ui: &mut Ui, a: &App, x: i32, y: i32) {
        let n = self.n(22);
        let key = (a.icon.clone(), a.path.clone(), n);
        if ui.icons.len() > 1024 {
            ui.icons.clear()
        }
        let icon = ui
            .icons
            .entry(key)
            .or_insert_with(|| icons::Icon::load(a, n));
        if !icon.draw(self.dc, self.n(x), self.n(y), n) {
            self.rounded(x, y, 22, 22, self.p.accent, self.p.accent);
            self.label(
                x,
                y,
                22,
                22,
                &a.name
                    .chars()
                    .next()
                    .unwrap_or('?')
                    .to_uppercase()
                    .collect::<String>(),
                1,
                self.p.inverse,
                DT_CENTER,
            );
        }
    }
    unsafe fn row(&self, ui: &mut Ui, v: &View, i: usize, y: i32) {
        let p = self.p;
        let pick = v.page == Page::Pick;
        let a = if pick {
            &ui.apps[i]
        } else {
            &ui.c.rules[i].app
        }
        .clone();
        let hot = matches!(v.hot,Hit::Row(k,_) if k==i);
        let selected = v.selected.contains(&a.id);
        let fg = if selected { p.inverse } else { p.fg };
        if hot || selected {
            self.fill(
                16,
                y,
                v.w - 32,
                44,
                if selected { p.accent } else { p.hover },
            )
        }
        if pick {
            self.glyph(
                35,
                y + 22,
                if selected { 0xe73d } else { 0xe739 },
                fg,
                false,
            );
            self.icon(ui, &a, 56, y + 11);

            let (open, bytes) = ui.usage.get(i).copied().unwrap_or_default();
            let mut info = if open {
                ui.tr("Ouverte", "Open")
            } else if engine::web(&a.id) {
                "Chrome"
            } else {
                ""
            }
            .to_owned();
            if bytes > 0 && open {
                info.push_str(&format!(
                    " - {} {}",
                    bytes.div_ceil(1048576),
                    ui.tr("Mo", "MB")
                ))
            }
            self.label(
                88,
                y,
                v.w - if info.is_empty() { 116 } else { 248 },
                44,
                &a.name,
                0,
                fg,
                0,
            );
            self.label(
                v.w - 156,
                y,
                128,
                44,
                &info,
                0,
                if selected { fg } else { p.sub },
                DT_RIGHT,
            );
            return;
        }
        for (col, x, width) in v.columns(&ui.c) {
            match col {
                0 => {
                    self.icon(ui, &a, x + 13, y + 10);
                    self.label(x + 44, y, width - 48, 44, &a.name, 0, fg, 0)
                }
                1 | 2 => {
                    let r = &ui.c.rules[i];
                    let label = if col == 1 {
                        format!("{} min", r.delay)
                    } else {
                        ui.action(r.action, &a).to_owned()
                    };
                    self.label(
                        x + 12,
                        y,
                        width - 35,
                        44,
                        &label,
                        0,
                        fg,
                        if col == 1 { DT_RIGHT } else { 0 },
                    );
                    self.glyph(
                        x + width - 14,
                        y + 22,
                        0xe70d,
                        if selected { fg } else { p.sub },
                        true,
                    )
                }
                3 => self.label(
                    x + 12,
                    y,
                    width - 15,
                    44,
                    &ui.c.rules[i].label(ui.c.en),
                    0,
                    fg,
                    0,
                ),
                _ => {
                    let hover = v.hot == Hit::Row(i, 4);
                    if hover {
                        self.rounded(x + 5, y + 7, 30, 30, 0xb42330, 0xb42330);
                    }
                    self.glyph(
                        x + 20,
                        y + 22,
                        0xe711,
                        if hover { 0xffffff } else { fg },
                        false,
                    )
                }
            }
        }
    }
    unsafe fn table(&self, ui: &mut Ui, v: &View) {
        let p = self.p;
        let pick = v.page == Page::Pick;
        let end = v.search_end();
        self.rounded(
            16,
            16,
            end - 16,
            36,
            p.surface,
            if v.editing { p.accent } else { p.edge },
        );
        self.glyph(30, 34, 0xe721, p.fg, false);
        if !v.editing {
            let hint = ui.tr("Filtrer les applications", "Filter apps");
            self.label(
                53,
                16,
                end - 80,
                36,
                if v.query.is_empty() { hint } else { &v.query },
                0,
                if v.query.is_empty() { p.sub } else { p.fg },
                0,
            );
        }
        if !v.query.is_empty() {
            if v.hot == Hit::Clear {
                self.rounded(end - 26, 22, 24, 24, p.hover, p.hover);
            }
            self.glyph(
                end - 14,
                34,
                0xe711,
                if v.hot == Hit::Clear { p.fg } else { p.sub },
                true,
            )
        }
        if pick {
            self.button(
                v.w - 272,
                v.h - 48,
                92,
                ui.tr("Annuler", "Cancel"),
                false,
                v.hot == Hit::Cancel,
            );
            self.button(
                v.w - 172,
                v.h - 48,
                156,
                ui.tr("Ajouter la sélection", "Add selected"),
                true,
                v.hot == Hit::Accept,
            );
        } else {
            for (i, g) in [
                0xe710,
                0xe8b7,
                if ui.paused { 0xe768 } else { 0xe769 },
                0xe713,
            ]
            .iter()
            .enumerate()
            {
                let x = v.tools()[i];
                let hit = Hit::Tool(i);
                if v.hot == hit || v.focus == hit {
                    self.rounded(
                        x - 18,
                        16,
                        36,
                        36,
                        if v.focus == hit { p.pressed } else { p.hover },
                        if v.focus == hit { p.accent } else { p.edge },
                    )
                }
                self.glyph(x, 34, *g, if i < 2 { p.blue } else { p.fg }, false)
            }
            self.fill(v.w - 61, 24, 1, 20, p.edge);
            self.fill(16, 64, v.w - 32, 36, p.head);
            self.fill(16, 100, v.w - 32, 1, p.edge);
            for (col, x, w) in v.columns(&ui.c) {
                if col == 4 {
                    continue;
                }
                if v.hot == Hit::Header(col) {
                    self.fill(x, 64, w, 36, p.hover)
                }
                let title = [
                    "Application",
                    ui.tr("Délai", "Delay"),
                    "Action",
                    ui.tr("État", "Status"),
                ][col];
                self.label(
                    x + 12,
                    64,
                    w - 24,
                    36,
                    title,
                    1,
                    p.fg,
                    if col == 1 { DT_RIGHT } else { 0 },
                );
                if ui.sort.0 == col {
                    self.glyph(
                        if col == 1 { x + 10 } else { x + w - 10 },
                        82,
                        if ui.sort.1 { 0xe70e } else { 0xe70d },
                        p.sub,
                        true,
                    )
                }
            }
        }
        let top = v.top();
        let bottom = v.bottom();
        self.fill(16, top, v.w - 32, bottom - top, p.surface);
        let saved = SaveDC(self.dc);
        IntersectClipRect(
            self.dc,
            self.n(16),
            self.n(top),
            self.n(v.w - 16),
            self.n(bottom),
        );
        if v.rows.is_empty() {
            let line = if pick && ui.inbox.is_some() {
                ui.tr("Recherche des applications…", "Finding apps…")
            } else if !v.query.is_empty() {
                ui.tr("Aucun résultat pour ce filtre", "No matching apps")
            } else if pick {
                ui.tr("Aucune application disponible", "No available apps")
            } else {
                ui.tr("Ajoutez une application avec +", "Add an app with +")
            };
            self.label(
                24,
                (top + bottom) / 2 - 24,
                v.w - 48,
                24,
                line,
                0,
                p.sub,
                DT_CENTER,
            );
            if !pick && v.query.is_empty() {
                self.label(
                    24,
                    (top + bottom) / 2,
                    v.w - 48,
                    24,
                    ui.tr(
                        "ou déposez un fichier .exe ou .lnk ici.",
                        "or drop an .exe or .lnk file here.",
                    ),
                    0,
                    p.sub,
                    DT_CENTER,
                )
            }
        }
        for (idx, &i) in v.rows.iter().enumerate().skip((v.scroll / 44) as usize) {
            let y = top + 44 * idx as i32 - v.scroll;
            if y >= bottom {
                break;
            }
            self.row(ui, v, i, y);
        }
        if v.max_scroll() > 0 {
            let (y, len) = v.thumb();
            self.rounded(v.w - 25, y, 6, len, p.sub, p.sub);
        }
        if let Some(y) = v.marker {
            self.fill(16, y, v.w - 32, 2, p.accent)
        }
        RestoreDC(self.dc, saved);
    }
    unsafe fn settings(&self, ui: &Ui, v: &View) {
        let p = self.p;
        let t = |a, b| ui.tr(a, b);
        let c = &ui.c;
        for (y, s) in [
            (20, t("Apparence", "Appearance")),
            (184, t("Démarrage", "Startup")),
            (256, t("Nouvelles applications", "New apps")),
        ] {
            self.label(24, y, 416, 20, s, 2, p.fg, 0)
        }
        for (k, y, lab, val) in [
            (
                0,
                FIELD_Y[0],
                t("Thème", "Theme"),
                [
                    t("Suivre le système", "Follow system"),
                    t("Clair", "Light"),
                    t("Sombre", "Dark"),
                ][c.theme as usize]
                    .to_owned(),
            ),
            (
                1,
                FIELD_Y[1],
                t("Langue", "Language"),
                if c.en { "English" } else { "Français" }.into(),
            ),
            (
                4,
                FIELD_Y[4],
                t("À partir de", "Memory threshold"),
                format!("{} {}", v.threshold, t("Mo de RAM", "MB of RAM")),
            ),
            (
                5,
                FIELD_Y[5],
                t("Délai d’inactivité par défaut", "Default idle time"),
                format!("{} min", v.delay),
            ),
        ] {
            let disabled = k == 4 && !v.auto;
            let fg = if disabled { p.sub } else { p.fg };
            let left = if k == 4 { 48 } else { 24 };
            self.label(left, y, 218 - left, 36, lab, 0, fg, 0);
            self.rounded(
                228,
                y,
                212,
                36,
                if disabled { p.head } else { p.surface },
                if v.focus == Hit::Field(k) {
                    p.accent
                } else if v.hot == Hit::Field(k) {
                    p.sub
                } else {
                    p.edge
                },
            );
            if !v.editing || v.focus != Hit::Field(k) {
                self.label(239, y, 175, 36, &val, 0, fg, 0)
            }
            if k < 2 {
                self.glyph(425, y + 18, 0xe70d, fg, true)
            } else {
                self.fill(415, y + 5, 1, 26, p.edge);
                self.glyph(427, y + 10, 0xe70e, fg, true);
                self.glyph(427, y + 26, 0xe70d, fg, true)
            }
        }
        for (i, y, label, checked) in [
            (
                6,
                FIELD_Y[6] + 4,
                t("Afficher les infobulles", "Show tooltips"),
                v.tips,
            ),
            (
                2,
                FIELD_Y[2] + 4,
                t(
                    "Ouvrir Quitter à la connexion Windows",
                    "Open Quitter when I sign in to Windows",
                ),
                v.start,
            ),
            (
                3,
                FIELD_Y[3] + 4,
                t(
                    "Ajouter automatiquement les applications gourmandes",
                    "Automatically add apps with high memory use",
                ),
                v.auto,
            ),
        ] {
            let hot = v.hot == Hit::Field(i);
            let fill = if checked {
                p.accent
            } else if hot {
                p.hover
            } else {
                p.surface
            };
            self.rounded(
                24,
                y,
                16,
                16,
                fill,
                if checked || hot { p.accent } else { p.sub },
            );
            if checked {
                self.glyph(32, y + 8, 0xe73e, p.inverse, true)
            }
            self.label(
                48,
                y - 4,
                392,
                24,
                label,
                0,
                if hot { p.blue } else { p.fg },
                0,
            );
        }
        let about = v.about_rect(c.en);
        let ok = v.ok_rect(c.en);
        self.button(
            24,
            FOOTER,
            about,
            t("À propos", "About"),
            false,
            v.hot == Hit::About,
        );
        self.button(
            ok,
            FOOTER,
            373 - ok,
            t("Enregistrer", "Save"),
            true,
            v.hot == Hit::Accept,
        );
        self.button(
            381,
            FOOTER,
            59,
            t("Annuler", "Cancel"),
            false,
            v.hot == Hit::Cancel,
        );
    }
}
pub unsafe fn draw(dc: HDC, d: i32, ui: &mut Ui, v: &View) {
    let p = palette(ui.dark);
    let sheet = Canvas {
        dc,
        d,
        p,
        fonts: [
            font(d, 12, false, false),
            font(d, 12, true, false),
            font(d, 16, true, false),
            font(d, 16, false, true),
            font(d, 10, false, true),
            font(d * 16, 12, false, false),
            font(d * 16, 12, true, false),
            font(d * 16, 16, true, false),
        ],
    };
    let saved = SaveDC(dc);
    SetBkMode(dc, TRANSPARENT as i32);
    sheet.fill(0, 0, v.w + 1, v.h + 1, p.bg);
    match v.page {
        Page::Main | Page::Pick => sheet.table(ui, v),
        Page::Settings => sheet.settings(ui, v),
        Page::Delay => {
            sheet.label(
                20,
                12,
                268,
                28,
                ui.tr("Minutes d’inactivité", "Minutes of inactivity"),
                0,
                p.fg,
                0,
            );
            sheet.rounded(20, 44, 268, 32, p.surface, p.accent);
            sheet.button(
                118,
                92,
                80,
                ui.tr("Annuler", "Cancel"),
                false,
                v.hot == Hit::Cancel,
            );
            sheet.button(
                208,
                92,
                80,
                ui.tr("Valider", "Apply"),
                true,
                v.hot == Hit::Accept,
            );
        }
    }
    if v.keyboard && !v.editing {
        let area = match v.focus {
            Hit::Row(i, col) => v.rows.iter().position(|&n| n == i).and_then(|k| {
                let y = v.top() + 44 * k as i32 - v.scroll;
                if y < v.top() || y + 44 > v.bottom() {
                    return None;
                }
                if v.page == Page::Pick {
                    return Some((18, y + 2, v.w - 36, 40));
                }
                v.columns(&ui.c)
                    .into_iter()
                    .find(|&(j, _, _)| j == col)
                    .map(|(_, x, w)| (x + 2, y + 2, w - 4, 40))
            }),
            Hit::Field(k) => Some(if matches!(k, 2 | 3 | 6) {
                (21, FIELD_Y[k] + 1, 422, 22)
            } else {
                (231, FIELD_Y[k] + 3, 206, 30)
            }),
            Hit::About => Some((27, FOOTER + 3, v.about_rect(ui.c.en) - 6, 26)),
            Hit::Accept => Some(match v.page {
                Page::Pick => (v.w - 169, v.h - 45, 150, 26),
                Page::Delay => (211, 95, 74, 26),
                _ => (
                    v.ok_rect(ui.c.en) + 3,
                    FOOTER + 3,
                    367 - v.ok_rect(ui.c.en),
                    26,
                ),
            }),
            Hit::Cancel => Some(match v.page {
                Page::Pick => (v.w - 269, v.h - 45, 86, 26),
                Page::Delay => (121, 95, 74, 26),
                _ => (384, FOOTER + 3, 53, 26),
            }),
            _ => None,
        };
        if let Some((x, y, w, h)) = area {
            DrawFocusRect(dc, &sheet.rect(x, y, w, h));
        }
    }
    RestoreDC(dc, saved);
}
